//! Generated outputs: a TypeScript module for the web client and a Kotlin object for Android. The
//! core carries none of the data.

use serde_json::Value;
use serde_json::json;

use crate::lists::{Lists, ProjectServer};

fn stun_value(s: &crate::lists::Stun) -> Value {
    json!({
        "host": s.host,
        "port": s.port,
        "url": s.url(),
        "operator": s.operator,
        "country": s.country,
        "privacyPolicy": s.privacy_policy,
        "lastVetted": s.last_vetted,
    })
}

fn project_value(p: &ProjectServer) -> Value {
    json!({
        "host": p.host,
        "path": p.path,
        "mailbox": p.mailbox(),
        "operator": p.operator,
        "country": p.country,
        "hoster": p.hoster,
        "privacyPolicy": p.privacy_policy,
        "imprint": p.imprint,
        "lastVetted": p.last_vetted,
        "status": p.status.as_str(),
        "live": p.is_live(),
    })
}

fn pretty(value: &Value) -> String {
    serde_json::to_string_pretty(value).unwrap_or_else(|_| "[]".into())
}

/// `public-lists.ts`: typed constants. Values are JSON, which is valid TypeScript.
pub fn web_module(lists: &Lists) -> String {
    let stun: Vec<Value> = lists.active_stun().map(stun_value).collect();
    let ice: Vec<Value> = lists
        .default_ice_stun()
        .iter()
        .map(|s| Value::String(s.url()))
        .collect();
    format!(
        "// {BANNER}\n\n\
    export interface PublicStun {{\n  readonly host: string;\n  readonly port: number;\n  /** `stun:<host>:<port>`. */\n  readonly url: string;\n  readonly operator: string;\n  readonly country: string;\n  readonly privacyPolicy: string | null;\n  readonly lastVetted: string;\n}}\n\n\
    export interface ProjectServer {{\n  readonly host: string;\n  /** WebSocket path of the signaling endpoint. */\n  readonly path: string;\n  /** The default mailbox entry, `r:<host><path>`. */\n  readonly mailbox: string;\n  readonly operator: string;\n  readonly country: string;\n  readonly hoster: string;\n  readonly privacyPolicy: string | null;\n  readonly imprint: string | null;\n  readonly lastVetted: string;\n  readonly status: \"pending\" | \"live\";\n  readonly live: boolean;\n}}\n\n\
    /** Curated STUN servers. */\nexport const PUBLIC_STUN_SERVERS: readonly PublicStun[] = {};\n\n\
    /** The STUN URLs of a default install: every entry of the first two distinct operators. */\nexport const DEFAULT_STUN_URLS: readonly string[] = {};\n\n\
    /** The project's own signaling server (`data/project-server.json`). Release builds keep it off while `live` is false. */\nexport const PROJECT_SERVER: ProjectServer = {};\n",
        pretty(&Value::Array(stun)),
        pretty(&Value::Array(ice)),
        pretty(&project_value(&lists.project)),
    )
}

fn kotlin_string(text: &str) -> String {
    // Validated text has no quote, backslash or dollar; escape anyway so the output stays valid.
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '$' => out.push_str("\\$"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn kotlin_opt(text: Option<&str>) -> String {
    text.map_or_else(|| "null".into(), kotlin_string)
}

/// `PublicLists.kt` in package `org.guardedsleep.app.config`.
pub fn kotlin_object(lists: &Lists) -> String {
    let mut out = format!(
        "// {BANNER}\npackage org.guardedsleep.app.config\n\n\
/** A curated public STUN server. */\n\
data class PublicStun(\n    val host: String,\n    val port: Int,\n    val url: String,\n    val operator: String,\n    val country: String,\n    val privacyPolicy: String?,\n    val lastVetted: String,\n)\n\n\
/** The project's own signaling server; release builds keep it off while `live` is false. */\n\
data class ProjectServer(\n    val host: String,\n    val path: String,\n    val mailbox: String,\n    val operator: String,\n    val country: String,\n    val hoster: String,\n    val privacyPolicy: String?,\n    val imprint: String?,\n    val lastVetted: String,\n    val status: String,\n    val live: Boolean,\n)\n\n\
object PublicLists {{\n    /** Curated STUN servers. */\n    val stunServers: List<PublicStun> =\n        listOf(\n"
    );
    for s in lists.active_stun() {
        out.push_str(&format!(
            "            PublicStun(\n                {},\n                {},\n                {},\n                {},\n                {},\n                {},\n                {},\n            ),\n",
            kotlin_string(&s.host),
            s.port,
            kotlin_string(&s.url()),
            kotlin_string(&s.operator),
            kotlin_string(&s.country),
            kotlin_opt(s.privacy_policy.as_deref()),
            kotlin_string(&s.last_vetted),
        ));
    }
    out.push_str("        )\n\n");
    let p = &lists.project;
    out.push_str(&format!(
        "    /** The project's own signaling server (`data/project-server.json`). */\n    val projectServer: ProjectServer =\n        ProjectServer(\n            {},\n            {},\n            {},\n            {},\n            {},\n            {},\n            {},\n            {},\n            {},\n            {},\n            {},\n        )\n}}\n",
        kotlin_string(&p.host),
        kotlin_string(&p.path),
        kotlin_string(&p.mailbox()),
        kotlin_string(&p.operator),
        kotlin_string(&p.country),
        kotlin_string(&p.hoster),
        kotlin_opt(p.privacy_policy.as_deref()),
        kotlin_opt(p.imprint.as_deref()),
        kotlin_string(&p.last_vetted),
        kotlin_string(p.status.as_str()),
        p.is_live(),
    ));
    out
}

// Below the functions on purpose: ai-health skips a file whose first 1024 bytes say "Do not edit",
// and this file is hand-written.
const BANNER: &str = "Generated by `public-lists` (crates/public-lists) from data/*.json. Do not edit and do not commit; `just gen` and the build regenerate it.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lists::tests::good;

    #[test]
    fn web_module_lists_stun_and_the_default_ice_urls() {
        let ts = web_module(&good());
        assert!(ts.contains("export const PUBLIC_STUN_SERVERS"));
        assert!(ts.contains("export const DEFAULT_STUN_URLS"));
        assert!(ts.contains("\"stun:a.example.net:443\""));
        assert!(!ts.contains("RELAYS"));
        assert!(ts.contains("export const PROJECT_SERVER"));
        assert!(ts.contains("\"mailbox\": \"r:gs.example.net/signaling\""));
        assert!(ts.contains("\"status\": \"pending\""));
        assert!(ts.contains("\"live\": false"));
    }

    #[test]
    fn kotlin_object_is_well_formed() {
        let kt = kotlin_object(&good());
        assert!(kt.starts_with("// Generated"));
        assert!(kt.contains("package org.guardedsleep.app.config"));
        assert!(kt.contains("val stunServers: List<PublicStun>"));
        assert!(!kt.contains("PublicRelay"));
        assert!(!kt.contains("defaultStunUrls"));
        assert!(kt.contains("val projectServer: ProjectServer"));
        assert!(kt.contains("\"r:gs.example.net/signaling\""));
        assert!(kt.contains("            false,\n        )\n}\n"));
        assert_eq!(kt.matches('(').count(), kt.matches(')').count());
    }

    #[test]
    fn kotlin_strings_are_escaped() {
        assert_eq!(kotlin_string("a\"b\\c$d"), "\"a\\\"b\\\\c\\$d\"");
    }
}
