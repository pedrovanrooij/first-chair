//! This workspace follows the rules.

#![allow(clippy::unwrap_used)]

use first_chair_architecture::{graph_from_metadata, violations};
use std::process::Command;

#[test]
fn this_workspace_follows_the_architecture() {
    let output = Command::new(env!("CARGO"))
        .args(["metadata", "--no-deps", "--format-version=1", "--locked"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let graph = graph_from_metadata(&output.stdout).unwrap();
    assert!(graph.contains_key("first-chair-core"), "{graph:?}");
    assert_eq!(violations(&graph), Vec::<String>::new());
}
