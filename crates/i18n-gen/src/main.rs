//! Localization generator: validates `locales/*.json` and emits web JSON and Android resources.

#![forbid(unsafe_code)]

mod android;
mod catalogue;
mod critical;
mod endonyms;
mod icu;
mod issues;
mod usage;
mod web;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use catalogue::{Catalogue, Report};
use issues::Issues;

const USAGE: &str = "usage: i18n-gen <check|web|android|all|locales> [--out <path>] [--web-out <dir>] [--android-out <dir>] [--locales <dir>]
  check     validate the catalogue, unused keys and Kotlin UI literals
  web       write web JSON bundles (+ pseudo.json, pseudo-rtl.json) to --out
  android   write Android res/values*/strings.xml to --out
  all       web + android (--web-out / --android-out, defaults to the app build dirs)
  locales   write the shipped locale tags, one per line, to the file --out (Android localeFilters)";

/// Generated files as (path relative to the output directory, content).
type Files = Vec<(String, String)>;

#[derive(Clone, Copy, PartialEq)]
enum Task {
    Check,
    Web,
    Android,
    All,
    Locales,
}

impl Task {
    fn parse(name: &str) -> Option<Task> {
        match name {
            "check" => Some(Task::Check),
            "web" => Some(Task::Web),
            "android" => Some(Task::Android),
            "all" => Some(Task::All),
            "locales" => Some(Task::Locales),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Task::Check => "check",
            Task::Web => "web",
            Task::Android => "android",
            Task::All => "all",
            Task::Locales => "locales",
        }
    }

    fn needs_out(self) -> bool {
        matches!(self, Task::Web | Task::Android | Task::Locales)
    }

    fn writes_web(self) -> bool {
        matches!(self, Task::Web | Task::All)
    }

    fn writes_android(self) -> bool {
        matches!(self, Task::Android | Task::All)
    }
}

/// The command line after the task name: `--flag value` pairs.
struct Args(Vec<String>);

impl Args {
    fn path(&self, flag: &str) -> Option<PathBuf> {
        self.0
            .windows(2)
            .find(|pair| pair[0] == flag)
            .map(|pair| PathBuf::from(&pair[1]))
    }
}

struct Options {
    task: Task,
    root: PathBuf,
    out: Option<PathBuf>,
    web_out: PathBuf,
    android_out: PathBuf,
    locales_dir: PathBuf,
}

impl Options {
    /// `Err` is a usage problem, exit code 2.
    fn parse(task: Task, args: &Args) -> Result<Options, String> {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let out = args.path("--out");
        if task.needs_out() && out.is_none() {
            return Err(format!("{}: --out <dir> is required", task.name()));
        }
        let web_out = args
            .path("--web-out")
            .or_else(|| out.clone().filter(|_| task == Task::Web))
            .unwrap_or_else(|| root.join("apps/web/src/lib/i18n/generated"));
        let android_out = args
            .path("--android-out")
            .or_else(|| out.clone().filter(|_| task == Task::Android))
            .unwrap_or_else(|| root.join("apps/android/ui-contract/build/generated/i18n/res"));
        let locales_dir = args
            .path("--locales")
            .unwrap_or_else(|| root.join("locales"));
        Ok(Options {
            task,
            root,
            out,
            web_out,
            android_out,
            locales_dir,
        })
    }
}

fn write(dir: &Path, files: &Files) -> std::io::Result<()> {
    for (rel, content) in files {
        let target = dir.join(rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Unchanged files stay untouched: `pnpm build` regenerates while the Vite dev server of the
        // E2E run watches the output, and any rewrite restarts it mid-test.
        if std::fs::read_to_string(&target).is_ok_and(|old| old == *content) {
            continue;
        }
        std::fs::write(target, content)?;
    }
    Ok(())
}

fn written(result: std::io::Result<()>) -> Result<(), ExitCode> {
    result.map_err(|e| {
        eprintln!("i18n: write failed: {e}");
        ExitCode::from(1)
    })
}

/// A locale that misses a critical key is not generated (an alarm is never mixed-language);
/// `check` still fails and names the key.
fn report_unshipped(task: Task, report: &Report, issues: &mut Issues) {
    for (l, problem) in &report.unshipped {
        if task == Task::Check {
            issues.push(format!("{l}: not shipped, {problem}"));
        } else {
            eprintln!("i18n: locale {l} is not generated: {problem}");
        }
    }
}

fn report_unused_keys(root: &Path, cat: &Catalogue, issues: &mut Issues) {
    let usage = usage::Usage::scan(&root.join("apps/android"), &root.join("apps/web/src"));
    let master = cat.master();
    issues.extend(usage::unused_keys(
        master.iter().map(|(k, _)| k.as_str()),
        &usage,
    ));
}

/// What a run produces from the catalogue.
struct Generated {
    cat: Catalogue,
    shipped: Catalogue,
    android: Files,
    web: Files,
}

/// Loads, validates and renders; every problem goes to `issues`.
fn generate(opts: &Options, issues: &mut Issues) -> Generated {
    let cat = catalogue::load(&opts.locales_dir, issues);
    let endonyms = endonyms::load(&opts.locales_dir, issues);
    endonyms.validate(&cat, issues);
    let report = catalogue::validate(&cat);
    issues.extend(report.errors.iter().cloned());
    report_unshipped(opts.task, &report, issues);
    if opts.task == Task::Check {
        report_unused_keys(&opts.root, &cat, issues);
    }
    let shipped = cat.without(&report.unshipped_locales());
    let mut android = android::render_android(&shipped, issues);
    android.push(endonyms::render_android_choices(&shipped, &endonyms));
    let web = match web::render_web(&shipped) {
        Ok(mut f) => {
            f.push(endonyms::render_web_module(&shipped, &endonyms));
            f
        }
        Err(e) => {
            issues.push(format!("web: {e}"));
            Vec::new()
        }
    };
    Generated {
        cat,
        shipped,
        android,
        web,
    }
}

/// Writes what the task asks for.
fn emit(opts: &Options, generated: &Generated) -> Result<(), ExitCode> {
    if opts.task.writes_web() {
        written(write(&opts.web_out, &generated.web))?;
    }
    if opts.task.writes_android() {
        written(write(&opts.android_out, &generated.android))?;
    }
    if let (Task::Locales, Some(target)) = (opts.task, &opts.out) {
        let tags: String = generated
            .shipped
            .tags()
            .iter()
            .map(|t| format!("{t}\n"))
            .collect();
        written(std::fs::write(target, tags))?;
    }
    Ok(())
}

/// The Kotlin UI-literal lint, then the summary line.
fn finish_check(opts: &Options, generated: &Generated) -> Result<(), ExitCode> {
    let status = Command::new("bash")
        .arg(opts.root.join("scripts/lint-ui-literals.sh"))
        .status()
        .map_err(|e| {
            eprintln!("i18n: cannot run lint-ui-literals.sh: {e}");
            ExitCode::from(1)
        })?;
    if !status.success() {
        return Err(ExitCode::from(status.code().unwrap_or(1) as u8));
    }
    println!(
        "i18n: {} messages x {} locales OK",
        generated.cat.master().len(),
        generated.cat.locales.len()
    );
    Ok(())
}

fn run(opts: &Options) -> Result<(), ExitCode> {
    let mut issues = Issues::default();
    let generated = generate(opts, &mut issues);
    if !issues.is_empty() {
        issues.print();
        return Err(ExitCode::from(1));
    }
    emit(opts, &generated)?;
    if opts.task == Task::Check {
        finish_check(opts, &generated)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let task = argv.first().and_then(|name| Task::parse(name));
    let Some(task) = task else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    let opts = match Options::parse(task, &Args(argv)) {
        Ok(opts) => opts,
        Err(problem) => {
            eprintln!("{problem}");
            return ExitCode::from(2);
        }
    };
    match run(&opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => code,
    }
}
