//! Where a resolved value is written: its own line, the ancestor's line for an inherited one, and the section's header
//! where nothing writes the key.

use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_ltx::{LtxFieldOrigin, LtxResolution};

use crate::declaration::LtxSourceLocation;
use crate::ltx_root_reader::LtxRootReader;
use crate::tests::ltx_map_source::LtxMapSource;

/// Line 1 includes the base; the child's header is on line 3.
const SYSTEM: &str = "#include \"base.ltx\"\n\n[wpn_child]:wpn_base\ncost = 200\n";

/// The base's header is on line 1, its `rpm` on line 3.
const BASE: &str = "[wpn_base]\ncost = 100\nrpm = 600\n";

#[test]
fn finds_the_line_that_writes_a_value_through_includes_and_inheritance() -> XrfResult {
  let source: LtxMapSource = LtxMapSource::new(&[("system.ltx", SYSTEM), ("base.ltx", BASE)]);
  let resolution: LtxResolution = source.resolve("system.ltx")?;
  let reader: LtxRootReader<'_> = LtxRootReader::new("system.ltx", "ltx", &resolution, &source);
  let at = |file: &str, line: u32| {
    Some(LtxSourceLocation {
      file: String::from(file),
      line,
    })
  };

  assert_eq!(
    reader.find_location("wpn_child", Some("cost"))?,
    at("system.ltx", 4),
    "its own line over the parent's"
  );
  assert_eq!(
    reader.find_location("wpn_child", Some("rpm"))?,
    at("base.ltx", 3),
    "an inherited value where the ancestor writes it"
  );
  assert_eq!(
    reader.find_location("wpn_child", Some("hud"))?,
    at("system.ltx", 3),
    "the header for a key nothing writes"
  );
  assert_eq!(reader.find_location("wpn_base", None)?, at("base.ltx", 1));
  assert_eq!(reader.find_location("wpn_none", Some("cost"))?, None);

  Ok(())
}

/// A dialect that ranks statements names a file without its directory: the section's own config, or a patch beside the
/// entry point.
#[test]
fn finds_the_config_a_ranked_origin_names_without_its_directory() -> XrfResult {
  let source: LtxMapSource = LtxMapSource::new(&[
    ("configs\\system.ltx", "#include \"items\\w_ak74.ltx\"\n"),
    ("configs\\items\\w_ak74.ltx", "[wpn_ak74]\ncost = 100\nrpm = 600\n"),
    ("configs\\mod_system_a.ltx", "\n![wpn_ak74]\nrpm = 900\n"),
  ]);
  let mut resolution: LtxResolution = source.resolve("configs\\system.ltx")?;

  for (key, file) in [("cost", "w_ak74.ltx"), ("rpm", "mod_system_a.ltx")] {
    resolution.provenance.insert(
      Arc::from("wpn_ak74"),
      Arc::from(key),
      LtxFieldOrigin::Loaded {
        file: Arc::from(file),
        depth: 0,
        operation: Box::from(""),
      },
    );
  }

  let reader: LtxRootReader<'_> = LtxRootReader::new("configs\\system.ltx", "dltx", &resolution, &source);
  let find = |key: &str| -> XrfResult<Option<(String, u32)>> {
    Ok(
      reader
        .find_location("wpn_ak74", Some(key))?
        .map(|location| (location.file, location.line)),
    )
  };

  assert_eq!(find("cost")?, Some((String::from("configs\\items\\w_ak74.ltx"), 2)));
  assert_eq!(find("rpm")?, Some((String::from("configs\\mod_system_a.ltx"), 3)));

  Ok(())
}
