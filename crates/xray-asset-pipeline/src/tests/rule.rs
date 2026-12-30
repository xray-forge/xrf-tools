//! Tests the files that a pattern names.

use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::rule::AssetPattern;

#[test]
fn names_files_by_a_pattern_with_one_wildcard_in_its_last_name() -> XrfResult {
  let matches = |pattern: &str, path: &str| -> XrfResult<bool> {
    Ok(pattern.parse::<AssetPattern>()?.matches(&XrayLogicalPath::new(path)?))
  };

  assert!(matches("sounds", "sounds/a/b.ogg")?);
  assert!(!matches("sounds", "sounds_old/b.ogg")?);
  assert!(matches("Levels\\MP_*", "levels/mp_pool/level")?);
  assert!(matches("shaders/r3/*.ps", "shaders/r3/deep/accum_base.ps")?);
  assert!(!matches("shaders/r3/*.ps", "shaders/r3/accum_volumetric.s")?);
  assert!(!matches("shaders/r3/*.ps", "shaders/r2/accum_base.ps")?);
  assert_eq!(
    "Shaders\\R3\\*.ps".parse::<AssetPattern>()?.to_string(),
    "shaders/r3/*.ps"
  );

  for text in [
    "",
    "levels/",
    "levels/*/level",
    "levels/*_*",
    "levels/mp_?*",
    "../levels",
  ] {
    assert!(text.parse::<AssetPattern>().is_err(), "{text}");
  }

  Ok(())
}
