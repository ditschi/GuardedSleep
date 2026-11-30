//! `gs-sim`: run `gs-scenario/1` files against the core, record `gs-trace/1` documents and lint
//! them. See README.md.

#![forbid(unsafe_code)]

use std::process::ExitCode;

mod cli;

use cli::Args;

const USAGE: &str = "usage:
  gs-sim list
  gs-sim run <scenario-name|path.json> [--seed N] [--trace-out DIR]
  gs-sim check [--seeds N]               run every scenario with seeds 1..=N (default 20)
  gs-sim bless-traces [--out DIR]        regenerate the curated traces (default: core vectors/traces)
  gs-sim lint-trace <file|dir>...
  gs-sim canary-scan --psk-b64url K [--psk-b64url K2 ...] [--parent-secret-hex H] [--turn-password P]
                    [--extra-canary-file F ...] <file|dir>...
                                         log canary: fail if a secret or plaintext SDP is in any file
  gs-sim canary-scan --self-check        plant every value in every encoding, expect the scanner to find it";

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let result = match argv.split_first() {
        Some((command, rest)) => cli::dispatch(command, &Args::new(rest)),
        None => Err(USAGE.to_owned()),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
