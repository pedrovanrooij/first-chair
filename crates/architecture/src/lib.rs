//! Checks that crate dependencies follow `docs/architecture.md`.

use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// Maps each workspace crate to the crates it depends on directly.
pub type Graph = BTreeMap<String, BTreeSet<String>>;

const PREFIX: &str = "first-chair-";

/// What a crate may depend on.
struct Rule {
    name: &'static str,
    /// Crates from this workspace.
    internal: &'static [&'static str],
    /// Third-party crates: `Only` these, or anything `Except` these.
    external: External,
}

enum External {
    Only(&'static [&'static str]),
    Except(&'static [&'static str]),
}

/// The rules from `docs/architecture.md`. Change both together, with an ADR.
const RULES: &[Rule] = &[
    Rule {
        name: "first-chair-core",
        internal: &[],
        external: External::Only(&["jiff"]),
    },
    Rule {
        name: "first-chair-resorts",
        internal: &["first-chair-core"],
        external: External::Except(&["worker"]),
    },
    Rule {
        name: "first-chair-tplink",
        internal: &["first-chair-core"],
        external: External::Except(&["worker"]),
    },
    Rule {
        name: "first-chair-worker",
        internal: &[
            "first-chair-core",
            "first-chair-resorts",
            "first-chair-tplink",
        ],
        external: External::Except(&[]),
    },
    Rule {
        name: "first-chair-architecture",
        internal: &[],
        external: External::Only(&["serde", "serde_json"]),
    },
];

/// Lists every way `graph` breaks the architecture rules. Empty means it follows them.
#[must_use]
pub fn violations(graph: &Graph) -> Vec<String> {
    let mut found = Vec::new();
    for (name, dependencies) in graph {
        let Some(rule) = RULES.iter().find(|rule| rule.name == name) else {
            found.push(format!(
                "{name} has no rule: add one here and in docs/architecture.md"
            ));
            continue;
        };
        for dependency in dependencies {
            if !rule.allows(dependency) {
                found.push(format!("{name} must not depend on {dependency}"));
            }
        }
    }
    found
}

impl Rule {
    fn allows(&self, dependency: &str) -> bool {
        if dependency.starts_with(PREFIX) {
            return self.internal.contains(&dependency);
        }
        match self.external {
            External::Only(allowed) => allowed.contains(&dependency),
            External::Except(banned) => !banned.contains(&dependency),
        }
    }
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
}

/// Reads the dependency graph from the JSON that `cargo metadata --no-deps` prints.
///
/// # Errors
///
/// Returns an error if `json` is not `cargo metadata` output.
pub fn graph_from_metadata(json: &[u8]) -> Result<Graph, serde_json::Error> {
    let metadata: Metadata = serde_json::from_slice(json)?;
    Ok(metadata
        .packages
        .into_iter()
        .map(|package| {
            let dependencies = package.dependencies.into_iter().map(|d| d.name).collect();
            (package.name, dependencies)
        })
        .collect())
}
