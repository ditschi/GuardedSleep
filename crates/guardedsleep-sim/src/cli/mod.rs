//! The `gs-sim` subcommands. Each returns `Ok(true)` on success, `Ok(false)` on a failed check
//! (exit 1) and `Err` with a message for a bad call (exit 2).

mod args;
mod canary_scan;
mod scenarios;
mod traces;

pub use args::{Args, Flag};

use crate::USAGE;

pub fn dispatch(command: &str, args: &Args) -> Result<bool, String> {
    match command {
        "list" => scenarios::list(),
        "run" => scenarios::run(args),
        "check" => scenarios::check(args),
        "bless-traces" => scenarios::bless(args),
        "lint-trace" => traces::lint(args),
        "canary-scan" => canary_scan::canary_scan(args),
        _ => Err(USAGE.to_owned()),
    }
}

#[cfg(test)]
mod tests;
