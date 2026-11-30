//! `gs-sim canary-scan`: the log canary over files (the emulator gate's logcat dumps, container
//! logs and result files). Prints canary names, encodings and places, never a value. Exit 1 on a
//! leak, 2 on a bad call.

use std::path::{Path, PathBuf};

use guardedsleep_sim::canary::{CanarySet, Scope};
use guardedsleep_sim::world::synthetic_psk;

use super::{Args, Flag};
use crate::USAGE;

/// Options that take a value, so the value is not a path to scan.
const VALUE_FLAGS: [Flag; 4] = [
    Flag::PSK_B64URL,
    Flag::PARENT_SECRET_HEX,
    Flag::TURN_PASSWORD,
    Flag::EXTRA_CANARY_FILE,
];

/// 64 hex digits to 32 bytes; any other text (non-ASCII included) is an error, never a panic.
pub(super) fn parse_hex_secret(h: &str) -> Result<Vec<u8>, String> {
    const ERR: &str = "canary-scan: --parent-secret-hex is not 64 hex digits";
    if h.len() != 64 {
        return Err(ERR.to_owned());
    }
    let digit = |b: u8| char::from(b).to_digit(16);
    h.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|[hi, lo]| {
            digit(*hi)
                .zip(digit(*lo))
                .and_then(|(h, l)| u8::try_from(h * 16 + l).ok())
        })
        .collect::<Option<Vec<u8>>>()
        .ok_or_else(|| ERR.to_owned())
}

/// The 32-byte key of a v4 invite (`{"v":4,"k":...}`) or of a bare base64url key. The expiry is not
/// checked: the scan runs after the code has expired.
pub(super) fn psk_from_invite_text(text: &str) -> Option<Vec<u8>> {
    let t = text.trim();
    let key = if t.starts_with('{') {
        serde_json::from_str::<serde_json::Value>(t)
            .ok()?
            .get("k")?
            .as_str()?
            .to_owned()
    } else {
        t.to_owned()
    };
    guardedsleep_core::pairing::decode_psk(&key).filter(|p| p.len() == 32)
}

fn files_under(path: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if !path.is_dir() {
        out.push(path.to_owned());
        return Ok(());
    }
    let mut entries: Vec<_> = std::fs::read_dir(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .collect();
    entries.sort();
    entries.iter().try_for_each(|e| files_under(e, out))
}

/// The gate's PSKs, the first unsuffixed and the others `_1`, `_2`, ...
fn add_gate_psks(set: &mut CanarySet, psks: &[String]) -> Result<(), String> {
    for (i, k) in psks.iter().enumerate() {
        let psk = guardedsleep_core::pairing::decode_psk(k)
            .filter(|p| p.len() == 32)
            .ok_or("canary-scan: --psk-b64url is not a 32-byte base64url key")?;
        let suffix = if i == 0 {
            String::new()
        } else {
            format!("_{i}")
        };
        set.add_pairing(&suffix, &psk);
    }
    Ok(())
}

/// Plants every kind of value and expects the scanner to find it.
fn self_check_run(set: &mut CanarySet, gate_psks_given: bool) -> Result<bool, String> {
    if !gate_psks_given {
        set.add_pairing("", &synthetic_psk("A"));
    }
    set.add_seed("seed", &[0x33; 32]);
    set.add_parent_secret(&[0x5C; 32]);
    set.add_pin_message(r#"{"type":"parent_pin","secret":"x","name":"y"}"#);
    set.add_turn_password("turn-password-for-the-self-check");
    set.add_sdp_markers();
    set.self_check()?;
    println!("canary self-check ok ({} canaries)", set.names().len());
    Ok(true)
}

/// Values of this run that the gate hands over: pairing codes read from a device screen (UI
/// journey), the parent secret and TURN passwords.
fn add_run_values(set: &mut CanarySet, args: &Args) -> Result<(), String> {
    // The file holds the invite text or a bare base64url key; the key gets every encoding of a
    // gate PSK. Names only, no value.
    for (i, f) in args.all(Flag::EXTRA_CANARY_FILE).iter().enumerate() {
        let text = std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
        let psk = psk_from_invite_text(&text)
            .ok_or("canary-scan: --extra-canary-file holds neither an invite nor a 32-byte key")?;
        set.add_pairing(&format!("_extra{i}"), &psk);
    }
    if let Some(h) = args.opt(Flag::PARENT_SECRET_HEX) {
        set.add_parent_secret(&parse_hex_secret(&h)?);
    }
    for p in args.all(Flag::TURN_PASSWORD) {
        set.add_turn_password(&p);
    }
    Ok(())
}

/// The operands: every argument that is neither an option nor the value of one, files and
/// directories expanded.
fn scan_paths(args: &Args) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    let mut skip = false;
    for a in args.iter() {
        if skip {
            skip = false;
        } else if VALUE_FLAGS.iter().any(|f| f.is(a)) {
            skip = true;
        } else {
            files_under(Path::new(a), &mut paths)?;
        }
    }
    if paths.is_empty() {
        return Err("canary-scan: no files to scan".to_owned());
    }
    Ok(paths)
}

/// Scans the files; `true` when none holds a canary.
fn scan_files(set: &CanarySet, paths: &[PathBuf]) -> Result<bool, String> {
    let mut leaks = 0;
    for f in paths {
        let data = std::fs::read(f).map_err(|e| format!("{}: {e}", f.display()))?;
        for hit in set.scan(&f.display().to_string(), &data, Scope::Log) {
            leaks += 1;
            println!("LEAK  {hit}");
        }
    }
    println!("canary scanned {} files, {leaks} leak(s)", paths.len());
    Ok(leaks == 0)
}

pub fn canary_scan(args: &Args) -> Result<bool, String> {
    let psks = args.all(Flag::PSK_B64URL);
    let mut set = CanarySet::new();
    add_gate_psks(&mut set, &psks)?;
    if args.has(Flag::SELF_CHECK) {
        return self_check_run(&mut set, !psks.is_empty());
    }
    if psks.is_empty() {
        return Err(USAGE.to_owned());
    }
    add_run_values(&mut set, args)?;
    set.add_sdp_markers();
    // The scanner must prove itself before its silence means anything.
    set.self_check()?;
    scan_files(&set, &scan_paths(args)?)
}
