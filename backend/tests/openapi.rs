//! Spécification OpenAPI : fichier versionné à jour et couverture de toutes les routes (sans base).

use std::collections::BTreeSet;

use gstock27_backend::openapi::{API_PREFIX, document};

const METHODS: [&str; 5] = ["get", "post", "put", "patch", "delete"];

/// `(chemin, méthode)` déclarés dans `routes/mod.rs`.
fn declared_routes() -> BTreeSet<(String, String)> {
    let src = include_str!("../src/routes/mod.rs");
    let mut out = BTreeSet::new();
    for chunk in src.split(".route(").skip(1) {
        let Some(start) = chunk.find('"') else {
            continue;
        };
        let rest = &chunk[start + 1..];
        let Some(end) = rest.find('"') else { continue };
        let path = &rest[..end];
        for m in METHODS {
            let call = format!("{m}(");
            let found = rest[end..].match_indices(&call).any(|(i, _)| {
                let before = rest[end..][..i].chars().last();
                !matches!(before, Some(c) if c.is_alphanumeric() || c == '_')
            });
            if found {
                out.insert((path.to_string(), m.to_string()));
            }
        }
    }
    out
}

fn documented_routes() -> BTreeSet<(String, String)> {
    let doc = serde_json::to_value(document()).unwrap_or_default();
    let mut out = BTreeSet::new();
    if let Some(paths) = doc["paths"].as_object() {
        for (path, item) in paths {
            let path = path.strip_prefix(API_PREFIX).unwrap_or(path);
            for m in METHODS {
                if item.get(m).is_some() {
                    out.insert((path.to_string(), m.to_string()));
                }
            }
        }
    }
    out
}

#[test]
fn openapi_covers_every_route() {
    let declared = declared_routes();
    let documented = documented_routes();
    assert!(
        declared.len() > 100,
        "analyse de routes/mod.rs : {declared:?}"
    );

    let missing: Vec<_> = declared
        .iter()
        .filter(|r| !documented.contains(*r))
        .collect();
    assert!(missing.is_empty(), "routes non documentées : {missing:?}");

    let unknown: Vec<_> = documented.difference(&declared).collect();
    assert!(
        unknown.is_empty(),
        "routes documentées absentes du routeur : {unknown:?}"
    );
}

#[test]
fn openapi_file_is_up_to_date() {
    let generated = document().to_pretty_json().unwrap_or_default();
    let committed = include_str!("../openapi.json");
    assert!(
        generated.trim_end() == committed.trim_end(),
        "openapi.json obsolète : cargo run --bin openapi > openapi.json"
    );
}
