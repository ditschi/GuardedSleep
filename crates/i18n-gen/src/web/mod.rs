//! Web JSON bundles: one nested JSON per shipped locale plus the two pseudo-locales.

use crate::catalogue::{Catalogue, Flat, MASTER, lookup};
mod pseudo;

use pseudo::{pseudo_message, pseudo_rtl_message};
use serde_json::{Map, Value};

/// The locale's messages in master order; keys it lacks fall back to the master text.
pub fn with_fallback(cat: &Catalogue, locale: &str) -> Flat {
    let own = cat.get(locale);
    cat.get(MASTER)
        .iter()
        .map(|(k, m)| (k.clone(), lookup(own, k).unwrap_or(m).to_string()))
        .collect()
}

/// Rebuilds the nested catalogue shape from flat dot paths, preserving order.
pub fn nest(flat: &Flat, map: &dyn Fn(&str) -> Result<String, String>) -> Result<Value, String> {
    let mut root = Map::new();
    for (path, msg) in flat {
        let parts: Vec<&str> = path.split('.').collect();
        let mut cur = &mut root;
        for p in &parts[..parts.len() - 1] {
            cur = cur
                .entry(p.to_string())
                .or_insert_with(|| Value::Object(Map::new()))
                .as_object_mut()
                .ok_or_else(|| format!("key \"{path}\" collides with a message"))?;
        }
        cur.insert(parts[parts.len() - 1].to_string(), Value::String(map(msg)?));
    }
    Ok(Value::Object(root))
}

fn pretty(v: &Value) -> String {
    format!(
        "{}\n",
        serde_json::to_string_pretty(v).expect("serializable")
    )
}

/// File name to JSON text: one per shipped locale plus `pseudo.json` and `pseudo-rtl.json`.
pub fn render_web(cat: &Catalogue) -> Result<Vec<(String, String)>, String> {
    let mut files = Vec::new();
    for l in cat.tags() {
        files.push((
            format!("{l}.json"),
            pretty(&nest(&with_fallback(cat, l), &|s| Ok(s.to_string()))?),
        ));
    }
    files.push((
        "pseudo.json".into(),
        pretty(&nest(cat.get(MASTER), &pseudo_message)?),
    ));
    files.push((
        "pseudo-rtl.json".into(),
        pretty(&nest(cat.get(MASTER), &pseudo_rtl_message)?),
    ));
    Ok(files)
}

#[cfg(test)]
mod tests;
