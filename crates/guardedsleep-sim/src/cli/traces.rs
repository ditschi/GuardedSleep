//! `gs-sim lint-trace`.

use std::path::PathBuf;

use guardedsleep_sim::json_files;
use guardedsleep_sim::lint::lint_trace;

use super::Args;
use crate::USAGE;

/// The files named on the command line, directories expanded to their `*.json` files.
fn trace_files(args: &Args) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for a in args.iter() {
        let p = PathBuf::from(a);
        if p.is_dir() {
            files.extend(json_files(&p)?);
        } else {
            files.push(p);
        }
    }
    Ok(files)
}

pub fn lint(args: &Args) -> Result<bool, String> {
    if args.is_empty() {
        return Err(USAGE.to_owned());
    }
    let mut ok = true;
    for f in trace_files(args)? {
        let text = std::fs::read_to_string(&f).map_err(|e| format!("{}: {e}", f.display()))?;
        let errs = lint_trace(&text);
        if errs.is_empty() {
            println!("ok    {}", f.display());
        } else {
            ok = false;
            println!("FAIL  {}", f.display());
            for e in errs {
                println!("        {e}");
            }
        }
    }
    Ok(ok)
}
