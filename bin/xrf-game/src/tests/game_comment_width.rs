//! Comments of the game's crates, its bridge and their wire keep to the width `rustfmt.toml` sets: stable rustfmt wraps
//! code to it and leaves comments alone. A line is a comment when it starts as one; code past the width is rustfmt's.

use std::fs;
use std::path::{Path, PathBuf};

use crate::tests::fixtures::list_rust_sources;

/// The directories checked, relative to the workspace.
const DIRECTORIES: &[&str] = &["bin/xrf-game", "bin/xrf-game-mcp", "crates/xrf-game-wire"];

/// Reads `max_width` from the `rustfmt.toml` of `workspace`.
fn read_max_width(workspace: &Path) -> usize {
  fs::read_to_string(workspace.join("rustfmt.toml"))
    .expect("rustfmt.toml reads")
    .lines()
    .find_map(|line| line.strip_prefix("max_width = "))
    .expect("rustfmt.toml sets max_width")
    .trim()
    .parse()
    .expect("max_width is a number")
}

/// Lists, as `file:line`, the comment lines of `source` longer than `max_width` characters.
fn find_wide_comments(file: &str, source: &str, max_width: usize) -> Vec<String> {
  source
    .lines()
    .enumerate()
    .filter(|(_, line)| line.trim_start().starts_with("//") && line.chars().count() > max_width)
    .map(|(index, _)| format!("{file}:{}", index + 1))
    .collect()
}

#[test]
fn keeps_every_comment_within_the_width_of_the_code() {
  let workspace: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
  let max_width: usize = read_max_width(&workspace);
  let mut wide: Vec<String> = Vec::new();

  for directory in DIRECTORIES {
    let sources: Vec<PathBuf> = list_rust_sources(&workspace.join(directory));

    assert!(!sources.is_empty(), "{directory} holds no sources");

    for path in sources {
      let file: String = path
        .strip_prefix(&workspace)
        .expect("a source below the workspace")
        .to_string_lossy()
        .replace('\\', "/");

      wide.extend(find_wide_comments(
        &file,
        &fs::read_to_string(&path).expect("a source reads"),
        max_width,
      ));
    }
  }

  assert!(
    wide.is_empty(),
    "{} comment lines are longer than {max_width} characters:\n{}\nWrap them with `cargo +nightly fmt -p <crate> -- \
     --config wrap_comments=true,comment_width={max_width}`, then run `cargo fmt --all`.",
    wide.len(),
    wide.join("\n")
  );
}

#[test]
fn names_each_comment_past_the_width_counted_in_characters() {
  let source: &str = "\
/// Fits the width.
/// Passes the width.
  // Passes it indented.
let text = \"// code is not a comment\";
";

  assert_eq!(
    find_wide_comments("src/main.rs", source, 19),
    vec!["src/main.rs:2", "src/main.rs:3"]
  );
}
