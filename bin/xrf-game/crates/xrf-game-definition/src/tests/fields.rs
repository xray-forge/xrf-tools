//! Fields that a part keeps, read again after the load with some changed.

use xrf_collections::OrderedMap;
use xrf_definition::DefinitionNames;

use crate::Definition;
use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::read::definition_fields::DefinitionFields;
use crate::read::definition_part::DefinitionPart;
use crate::read::definition_reader::DefinitionReader;
use crate::read::definition_reference::DefinitionReference;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_schema::DefinitionSchema;
use crate::tests::fixtures::{BASE, Effect, EffectKind, MOD, layer};

struct ClimateKind;

impl DefinitionKind for ClimateKind {
  const NAME: &'static str = "climate";
}

/// A climate.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = ClimateKind)]
struct Climate {
  /// Its named sets of values.
  presets: OrderedMap<String, Preset>,
}

/// Set that is checked at the load as [`Values`], and kept as written.
#[derive(Clone, Debug, PartialEq)]
struct Preset {
  written: DefinitionFields,
}

impl DefinitionPart for Preset {
  fn describe() -> &'static DefinitionSchema {
    Values::describe()
  }

  fn read(reader: &mut DefinitionReader<'_>) -> Option<Self> {
    Values::read(reader)?;

    Some(Self {
      written: reader.list_fields().into_declared::<Values>(),
    })
  }
}

/// Values of a set.
#[derive(Clone, Debug, Definition, PartialEq)]
struct Values {
  /// How much it rains.
  #[field(min = 0)]
  rain: Option<f32>,
  /// How strong each wind is.
  winds: Option<Winds>,
  /// What the rain does.
  effect: Option<DefinitionReference<EffectKind>>,
}

/// Strength of each wind.
#[derive(Clone, Debug, Definition, PartialEq)]
struct Winds {
  /// The north wind.
  #[field(default = 1, min = 0)]
  north: f32,
  /// The south wind.
  #[field(default = 1, min = 0)]
  south: f32,
}

const CLIMATE: &str = "\
[climate.zone.presets.mild]
rain = 0.5
winds = { north = 0.3, south = 0.4 }
effect = bleeding

[effect.bleeding]
kind = timed
";

/// Loads [`CLIMATE`] and a mod's `patch`, and returns the fields of the preset `mild`, the names, and every issue.
fn load(patch: &str) -> (Option<DefinitionFields>, DefinitionNames, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<Climate>().with::<Effect>(),
    &[layer(&[(BASE, CLIMATE)]), layer(&[(MOD, patch)])],
  );
  let names: DefinitionNames = loader.collect_names();
  let written: Option<DefinitionFields> = loader
    .read::<Climate>()
    .get("zone")
    .map(|climate| climate.presets["mild"].written.clone());

  loader.read::<Effect>();

  (
    written,
    names,
    loader.finish().iter().map(ToString::to_string).collect(),
  )
}

#[test]
fn reads_the_kept_fields_again_with_a_patch_and_a_change_over_them() {
  let (written, names, issues) = load("![climate.zone]\npresets.mild.winds.south = 0.6\n");
  let mut written: DefinitionFields = written.expect("the preset");

  assert_eq!(issues, [""; 0]);
  assert_eq!(
    written.to_string(),
    "effect = bleeding, rain = 0.5, winds.north = 0.3, winds.south = 0.6"
  );

  written.set("winds.north", "0.9");

  let values: Values = written.read(&names).expect("values");

  assert_eq!(values.rain, Some(0.5));
  assert_eq!(values.winds, Some(Winds { north: 0.9, south: 0.6 }));
  assert_eq!(values.effect.expect("an effect").get_name(), "bleeding");
}

#[test]
fn sets_a_field_that_the_part_leaves_out() {
  let mut written: DefinitionFields = DefinitionFields::default();

  written.set("winds.north", "2");

  let values: Values = written.read(&DefinitionNames::default()).expect("values");

  assert_eq!((values.rain, values.effect), (None, None));
  assert_eq!(values.winds, Some(Winds { north: 2.0, south: 1.0 }));
}

#[test]
fn leaves_out_a_field_that_a_load_only_warns_of_so_the_kept_ones_still_read() {
  let (written, names, issues) = load("![climate.zone]\npresets.mild.snow = 1\n");
  let written: DefinitionFields = written.expect("the preset");

  assert_eq!(
    issues,
    ["mod.ltx:2: warning: [climate.zone] presets.mild.snow: nothing reads it"]
  );
  assert!(!written.contains("snow"));
  assert_eq!(written.read::<Values>(&names).expect("values").rain, Some(0.5));
}

#[test]
fn merges_the_fields_of_another_part_over_its_own() {
  let (written, names, _) = load("");
  let mut written: DefinitionFields = written.expect("the preset");
  let mut other: DefinitionFields = DefinitionFields::default();

  other.set("rain", "0.7");
  other.set("winds.north", "2");
  written.merge(&other);

  let values: Values = written.read(&names).expect("values");

  assert_eq!(values.rain, Some(0.7));
  assert_eq!(values.winds, Some(Winds { north: 2.0, south: 0.4 }));
}

#[test]
fn refuses_a_change_that_no_definition_could_write() {
  let (written, names, _) = load("");
  let written: DefinitionFields = written.expect("the preset");
  let refuse = |path: &str, text: &str| -> Vec<String> {
    let mut changed: DefinitionFields = written.clone();

    changed.set(path, text);

    changed
      .read::<Values>(&names)
      .expect_err("refused")
      .iter()
      .map(|issue| format!("{}: {}", issue.path, issue.message))
      .collect()
  };

  assert_eq!(refuse("rain", "-1"), ["rain: is -1, and takes a number from 0"]);
  assert_eq!(refuse("rian", "1"), ["rian: nothing reads it; did you mean 'rain'?"]);
  assert_eq!(refuse("winds", "1"), ["winds: holds fields of its own, not a value"]);
  assert_eq!(
    refuse("effect", "bleding"),
    ["effect: nothing declares [effect.bleding]; did you mean 'bleeding'?"]
  );
}

#[test]
fn reports_a_bad_field_of_the_kept_part_at_its_line() {
  let (written, _, issues) = load("![climate.zone]\npresets.mild.rain = -1\n");

  assert!(written.is_none());
  assert_eq!(
    issues,
    ["mod.ltx:2: failure: [climate.zone] presets.mild.rain: is -1, and takes a number from 0"]
  );
}

#[test]
fn a_reference_to_what_is_read_apart_is_no_failure_and_one_to_nothing_names_the_closest() {
  let read = |others: &str, bleeding: &str| {
    let others: DefinitionNames =
      DefinitionLoader::new(DefinitionKinds::default(), &[layer(&[(MOD, others)])]).collect_names();
    let mut loader: DefinitionLoader = DefinitionLoader::new(
      DefinitionKinds::default().with::<Climate>(),
      &[layer(&[(BASE, &format!("[climate.zone.presets.mild]\n{bleeding}"))])],
    )
    .with_others(others);

    loader.read::<Climate>();

    (
      loader.has_failures(),
      loader.finish().iter().map(ToString::to_string).collect::<Vec<String>>(),
    )
  };
  let field: &str = "rain = 0.5\nwinds = { north = 0.3, south = 0.4 }\neffect = bleeding\n";

  assert_eq!(read("[effect.bleeding]\n", field), (false, Vec::new()));

  let (has_failures, issues): (bool, Vec<String>) = read("[effect.bleedin]\n", field);

  assert!(has_failures);
  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(issues[0].contains("nothing declares [effect.bleeding]; did you mean 'bleedin'?"));

  let (_, issues): (bool, Vec<String>) = read("[effect.bleedin]\n[[broken\n", field);

  assert_eq!(issues, [""; 0], "a file of the others that does not parse may hold it");
}
