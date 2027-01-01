use xrf_collections::BTreeMap;
use xrf_definition::DefinitionIssues;
use xrf_math::glam::Vec3;

use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::read::definition_named_values::DefinitionNamedValues;
use crate::schema::definition_kind::DefinitionKind;
use crate::tests::fixtures::{BASE, layer};
use crate::write::definition_writer::DefinitionWriter;
use crate::write::written_definition::WrittenDefinition;
use crate::{Definition, DefinitionChoice};

struct LampKind;

impl DefinitionKind for LampKind {
  const NAME: &'static str = "lamp";
}

/// A lamp.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = LampKind)]
struct Lamp {
  /// Its label.
  label: Option<String>,
  /// How bright it is.
  #[field(default = 1.0, min = 0)]
  brightness: f32,
  /// How many bulbs it takes.
  #[field(default = 1)]
  bulbs: u8,
  /// Which of them are lit.
  lit: Vec<u8>,
  /// How it is lit.
  #[field(default = "steady")]
  mode: LampMode,
  /// Its shade; without one it has none.
  shade: Option<LampShade>,
  /// What hangs from it.
  charms: Vec<LampShade>,
  /// How high each of its hooks is.
  hooks: DefinitionNamedValues<i32>,
}

/// A shade.
#[derive(Clone, Debug, Definition, PartialEq)]
struct LampShade {
  /// Its colour.
  #[field(default = "1, 1, 1", min = 0)]
  color: Vec3,
  /// How wide it is.
  #[field(default = 0.5)]
  width: f32,
}

#[derive(Clone, Copy, Debug, DefinitionChoice, Eq, PartialEq)]
enum LampMode {
  /// Always.
  Steady,
  /// Now and then.
  Flickering,
}

fn write(definition: &WrittenDefinition) -> String {
  let mut text: String = String::new();

  definition.write("hall", &mut text);

  text
}

#[test]
fn leaves_out_defaults_however_they_are_written_and_keeps_parts_there_only_by_a_field() {
  let mut writer: DefinitionWriter = DefinitionWriter::new::<Lamp>();

  writer.write("brightness", 1);
  writer.write("mode", "flickering");
  writer.start_part("shade");
  writer.write("color", "1.0,1,1");
  writer.write("width", 0.5);
  writer.start_part("charms");
  writer.write("1.width", 0.50);
  writer.write("2.color", "1, 1, 1");
  writer.write("2.width", 2);

  let written: WrittenDefinition = writer.finish();
  let text: String = write(&written);
  let mut loader: DefinitionLoader =
    DefinitionLoader::new(DefinitionKinds::default().with::<Lamp>(), &[layer(&[(BASE, &text)])]);
  let shade = |width: f32| LampShade {
    color: Vec3::ONE,
    width,
  };
  let lamp: Lamp = loader.read().remove("hall").expect("the lamp");
  let issues: DefinitionIssues = loader.finish();

  assert_eq!(
    text,
    "[lamp.hall]\nmode = flickering\n\n[lamp.hall.shade]\nwidth = 0.5\n\n\
     [lamp.hall.charms]\n1.width = 0.5\n2.width = 2\n"
  );
  assert!(written.get_issues().is_empty() && issues.iter().next().is_none());
  assert_eq!(
    lamp,
    Lamp {
      label: None,
      brightness: 1.0,
      bulbs: 1,
      lit: Vec::new(),
      mode: LampMode::Flickering,
      shade: Some(shade(0.5)),
      charms: vec![shade(0.5), shade(2.0)],
      hooks: DefinitionNamedValues(BTreeMap::new()),
    }
  );
}

#[test]
fn quotes_a_text_that_would_read_as_a_list_or_a_record() {
  for label in ["[old] lamp", "{rare}", "old [lamp]"] {
    let mut writer: DefinitionWriter = DefinitionWriter::new::<Lamp>();

    writer.write("label", label);

    let mut loader: DefinitionLoader = DefinitionLoader::new(
      DefinitionKinds::default().with::<Lamp>(),
      &[layer(&[(BASE, &write(&writer.finish()))])],
    );

    assert_eq!(
      loader
        .read::<Lamp>()
        .remove("hall")
        .and_then(|lamp| lamp.label)
        .as_deref(),
      Some(label)
    );
  }
}

#[test]
fn writes_a_definition_of_nothing_but_defaults_as_its_header() {
  let mut writer: DefinitionWriter = DefinitionWriter::new::<Lamp>();

  writer.write("brightness", 1.0);

  assert_eq!(write(&writer.finish()), "[lamp.hall]\n");
}

#[test]
fn tells_of_each_field_the_game_would_not_take() {
  let mut writer: DefinitionWriter = DefinitionWriter::new::<Lamp>();

  writer.write("brightnes", 1.0);
  writer.write("brightness", -1.0);
  writer.write("bulbs", 256);
  writer.write("lit", "1, 300");
  writer.write("mode", "off");
  writer.start_part("shade");
  writer.write("color.red", 1.0);

  assert_eq!(
    writer.finish().get_issues(),
    [
      "brightnes: nothing reads it; did you mean 'brightness'?",
      "brightness: is -1, and takes a number from 0",
      "bulbs: '256' is no whole number from 0 to 255",
      "lit: '300' is no whole number from 0 to 255",
      "mode: 'off' is none of steady, flickering",
      "shade.color: holds one value, not fields of its own",
    ]
  );
}

#[test]
fn names_a_choice_as_definitions_write_it() {
  assert_eq!(LampMode::Steady.get_name(), "steady");
}

#[test]
fn writes_values_under_names_of_their_own_and_reads_them_back() {
  let mut writer: DefinitionWriter = DefinitionWriter::new::<Lamp>();

  writer.start_part("hooks");
  writer.write("left", 2);
  writer.write("right", 3);

  let text: String = write(&writer.finish());
  let mut loader: DefinitionLoader =
    DefinitionLoader::new(DefinitionKinds::default().with::<Lamp>(), &[layer(&[(BASE, &text)])]);
  let lamp: Lamp = loader.read().remove("hall").expect("the lamp");

  assert!(loader.finish().iter().next().is_none(), "{text}");
  assert_eq!(
    lamp
      .hooks
      .0
      .iter()
      .map(|(name, height)| (name.as_str(), *height))
      .collect::<Vec<_>>(),
    [("left", 2), ("right", 3)]
  );
}
