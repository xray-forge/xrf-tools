//! Vectors, written as three numbers on one line.

use xrf_math::glam::Vec3;

use crate::Definition;
use crate::issue::definition_issues::DefinitionIssues;
use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::tests::fixtures::{BASE, EffectKind, layer};

/// A light.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = EffectKind)]
struct Light {
  /// Its colour.
  #[field(min = 0)]
  color: Vec3,
  /// Where it stands.
  #[field(default = "0, 1, 0", unit = "metres")]
  position: Vec3,
}

fn read(fields: &str) -> (Option<Light>, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<Light>(),
    &[layer(&[(BASE, &format!("[effect.lamp]\n{fields}\n"))])],
  );
  let light: Option<Light> = loader.read::<Light>().remove("lamp");
  let issues: DefinitionIssues = loader.finish();

  (light, issues.iter().map(ToString::to_string).collect())
}

#[test]
fn a_vector_reads_from_three_numbers_and_keeps_its_default() {
  assert_eq!(read("color = [0.6, 0.5, 1.3]"), read("color = 0.6,0.5 , 1.3"));
  assert_eq!(
    read("color = 0.6,0.5 , 1.3"),
    (
      Some(Light {
        color: Vec3::new(0.6, 0.5, 1.3),
        position: Vec3::Y,
      }),
      Vec::new()
    )
  );
}

#[test]
fn a_vector_of_other_than_three_numbers_or_past_its_bounds_is_refused() {
  for (color, message) in [
    ("0.6, 0.5", "holds 2 numbers, and takes three split by commas"),
    ("1, 2, 3, 4", "holds 4 numbers, and takes three split by commas"),
    ("[1, 2]", "holds 2 numbers, and takes three split by commas"),
    ("1, two, 3", "'two' is no number"),
    ("1, , 3", "'' is no number"),
    ("0.6, -0.5, 1", "is 0.6, -0.5, 1, and takes a number from 0"),
  ] {
    assert_eq!(
      read(&format!("color = {color}")),
      (
        None,
        vec![format!("base.ltx:2: failure: [effect.lamp] color: {message}")]
      )
    );
  }
}
