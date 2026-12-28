//! Scan of the workspace sources for serialized `Duration` fields that lack the millisecond helper.

use std::path::{Path, PathBuf};

fn get_duration_field_name(line: &str) -> Option<&str> {
  let declaration: &str = line.trim();
  let declaration: &str = declaration.strip_prefix("pub ").unwrap_or(declaration);
  let (name, rest) = declaration.split_once(": ")?;

  if !name.chars().all(|char| char.is_ascii_alphanumeric() || char == '_') || name.is_empty() {
    return None;
  }

  // A struct literal's field, `took: Duration::ZERO,` or `took: Some(elapsed),`, is a value, not a declaration.
  if rest.contains('(') || rest.contains("Duration::") {
    return None;
  }

  rest
    .split(|char: char| !(char.is_ascii_alphanumeric() || char == '_'))
    .any(|token| token == "Duration")
    .then_some(name)
}

#[test]
fn test_finds_a_duration_in_any_field_type() {
  assert_eq!(get_duration_field_name("  pub took: Duration,"), Some("took"));
  assert_eq!(get_duration_field_name("  took: Option<Duration>,"), Some("took"));
  assert_eq!(get_duration_field_name("  runs: Vec<Duration>,"), Some("runs"));
  assert_eq!(get_duration_field_name("  parts: [Duration; 4],"), Some("parts"));
  assert_eq!(get_duration_field_name("  took: std::time::Duration,"), Some("took"));
  assert_eq!(get_duration_field_name("  stats: DurationStats,"), None);
  assert_eq!(get_duration_field_name("  count: u64,"), None);
  assert_eq!(get_duration_field_name("  took: Duration::ZERO,"), None);
  assert_eq!(get_duration_field_name("  took: Some(Duration::from_millis(7)),"), None);
}

fn collect_sources(directory: &Path, sources: &mut Vec<PathBuf>) {
  let Ok(entries) = xrf_fs::read_dir(directory) else {
    return;
  };

  for entry in entries.flatten() {
    let path: PathBuf = entry.path();

    if path.is_dir() {
      if !matches!(
        path.file_name().and_then(|name| name.to_str()),
        Some("target" | "node_modules")
      ) {
        collect_sources(&path, sources);
      }
    } else if path.extension().is_some_and(|extension| extension == "rs") {
      sources.push(path);
    }
  }
}

/// Returns whether `line` derives serde's `Serialize`, and not a trait whose name only ends in it.
fn derives_serialize(line: &str) -> bool {
  line.contains("derive(")
    && line
      .split(|character: char| !character.is_alphanumeric() && character != '_')
      .any(|name| name == "Serialize")
}

#[test]
fn derives_of_other_traits_are_no_serde_ones() {
  assert!(derives_serialize("#[derive(Clone, Serialize)]"));
  assert!(derives_serialize("#[derive(serde::Serialize)]"));
  assert!(!derives_serialize("#[derive(Clone, StateSerialize)]"));
}

#[test]
fn every_serialized_duration_is_a_millisecond_count() {
  let workspace: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    .parent()
    .and_then(Path::parent)
    .expect("the units crate to sit inside the workspace")
    .to_path_buf();

  let mut sources: Vec<PathBuf> = Vec::new();

  collect_sources(&workspace, &mut sources);
  sources.sort();

  assert!(!sources.is_empty(), "the workspace should hold Rust sources to audit");

  let mut unannotated: Vec<String> = Vec::new();

  for source in &sources {
    let Ok(contents) = xrf_fs::read_to_string(source) else {
      continue;
    };

    let lines: Vec<&str> = contents.lines().collect();
    let mut is_serialized: bool = false;

    for (index, line) in lines.iter().enumerate() {
      if derives_serialize(line) {
        is_serialized = true;
      } else if line.starts_with('}') {
        is_serialized = false;
      }

      if !is_serialized {
        continue;
      }

      let Some(field) = get_duration_field_name(line) else {
        continue;
      };

      // Attributes and doc comments stack above a field, and these carry a specta one too.
      let attributes: String = lines[index.saturating_sub(6)..index].join("\n");

      if !attributes.contains("duration_ms") {
        unannotated.push(format!(
          "{}:{}  {field}",
          source
            .strip_prefix(&workspace)
            .unwrap_or(source)
            .display()
            .to_string()
            .replace('\\', "/"),
          index + 1
        ));
      }
    }
  }

  assert!(
    unannotated.is_empty(),
    "these serialized durations would emit a `{{ secs, nanos }}` object instead of a millisecond \
     count. Add `#[serde(with = \"xrf_units::duration_ms\")]`, or \
     `#[serde(with = \"xrf_units::optional_duration_ms\")]` for an `Option`; a sequence needs a helper in \
     `xrf-units` first:\n  {}",
    unannotated.join("\n  ")
  );
}
