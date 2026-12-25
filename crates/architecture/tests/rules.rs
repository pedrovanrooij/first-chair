//! The rules catch each kind of bad dependency.

#![allow(clippy::unwrap_used)]

use first_chair_architecture::{Graph, violations};

fn graph(extra: &[(&str, &str)]) -> Graph {
    let mut graph: Graph = [
        ("first-chair-core", vec!["jiff"]),
        ("first-chair-resorts", vec!["first-chair-core"]),
        ("first-chair-tplink", vec!["first-chair-core"]),
        (
            "first-chair-worker",
            vec![
                "first-chair-core",
                "first-chair-resorts",
                "first-chair-tplink",
                "worker",
            ],
        ),
        ("first-chair-architecture", vec!["serde_json"]),
    ]
    .into_iter()
    .map(|(name, deps)| (name.into(), deps.into_iter().map(Into::into).collect()))
    .collect();
    for (from, to) in extra {
        graph
            .entry((*from).into())
            .or_default()
            .insert((*to).into());
    }
    graph
}

#[test]
fn the_intended_design_is_allowed() {
    assert_eq!(violations(&graph(&[])), Vec::<String>::new());
}

#[test]
fn each_bad_dependency_is_reported() {
    for (from, to) in [
        ("first-chair-core", "first-chair-tplink"),
        ("first-chair-core", "worker"),
        ("first-chair-core", "reqwest"),
        ("first-chair-resorts", "first-chair-tplink"),
        ("first-chair-resorts", "worker"),
        ("first-chair-tplink", "first-chair-resorts"),
        ("first-chair-tplink", "worker"),
        ("first-chair-worker", "first-chair-architecture"),
    ] {
        let found = violations(&graph(&[(from, to)]));
        assert_eq!(found.len(), 1, "{from} -> {to}: {found:?}");
        assert!(
            found[0].contains(from) && found[0].contains(to),
            "{found:?}"
        );
    }
}

#[test]
fn a_crate_without_rules_is_reported() {
    let found = violations(&graph(&[("first-chair-extra", "jiff")]));
    assert_eq!(found.len(), 1);
    assert!(found[0].contains("first-chair-extra"));
}
