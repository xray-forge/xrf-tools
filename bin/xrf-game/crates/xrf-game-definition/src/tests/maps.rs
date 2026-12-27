//! Parts under names of their own: their reading, their patches, their refusals and their writing.

use xrf_collections::BTreeMap;

use crate::Definition;
use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::schema::definition_kind::DefinitionKind;
use crate::tests::fixtures::{BASE, MOD, layer};
use crate::write::definition_writer::DefinitionWriter;

struct DoorKind;

impl DefinitionKind for DoorKind {
  const NAME: &'static str = "door";
}

/// A door.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = DoorKind)]
struct Door {
  /// Its states.
  states: BTreeMap<String, DoorState>,
}

/// A state of a door.
#[derive(Clone, Debug, Definition, PartialEq)]
struct DoorState {
  /// Its sound.
  sound: String,
  /// For how long.
  #[field(default = 1)]
  hours: u8,
  /// The states it moves to.
  moves: Vec<DoorMove>,
}

/// A move of a door.
#[derive(Clone, Debug, Definition, PartialEq)]
struct DoorMove {
  /// State it moves to.
  to: String,
}

/// Loads the door `a` from a base layer and a mod's, with every issue as a line.
fn load(base: &str, patch: &str) -> (Option<Door>, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<Door>(),
    &[layer(&[(BASE, base)]), layer(&[(MOD, patch)])],
  );
  let door: Option<Door> = loader.read().remove("a");

  (door, loader.finish().iter().map(ToString::to_string).collect())
}

const DOOR: &str = "\
[door.a.states.closed]
sound = creak
moves.1.to = opened

[door.a.states]
opened = { sound = click, hours = 3 }
";

#[test]
fn reads_parts_by_their_names_and_patches_one_of_them() {
  let (door, issues) = load(DOOR, "");
  let states: BTreeMap<String, DoorState> = door.expect("the door").states;

  assert_eq!(issues, [""; 0]);
  assert_eq!(states.keys().collect::<Vec<_>>(), ["closed", "opened"]);
  assert_eq!(states["closed"].moves[0].to, "opened");
  assert_eq!((states["closed"].hours, states["opened"].hours), (1, 3));

  let (door, issues) = load(
    DOOR,
    "![door.a]\n!states.opened\nstates.closed.hours = 2\nstates.locked.sound = clack\n",
  );
  let states: BTreeMap<String, DoorState> = door.expect("the door").states;

  assert_eq!(issues, [""; 0]);
  assert_eq!(states.keys().collect::<Vec<_>>(), ["closed", "locked"]);
  assert_eq!((states["closed"].sound.as_str(), states["closed"].hours), ("creak", 2));
}

#[test]
fn refuses_a_part_that_is_numbered_or_holds_no_fields_and_tells_the_fields_it_lacks() {
  for (line, expected) in [
    (
      "states.1.sound = creak",
      "failure: [door.a] states.1: is a part under a name of its own, which is no number",
    ),
    (
      "states.closed = creak",
      "failure: [door.a] states.closed: holds fields of its own, not a value",
    ),
    (
      "states = closed",
      "failure: [door.a] states: holds parts, each under a name of its own, not a value",
    ),
    (
      "states.closed.hours = 2",
      "failure: [door.a] states.closed.sound: is missing",
    ),
    (
      "states.closed = { sound = creak, hour = 2 }",
      "warning: [door.a] states.closed.hour: nothing reads it; did you mean 'hours'?",
    ),
  ] {
    let issues: Vec<String> = load(&format!("[door.a]\n{line}\n"), "").1;

    assert!(
      issues.contains(&format!("base.ltx:2: {expected}")),
      "{line}: {issues:?}"
    );
  }
}

#[test]
fn writes_parts_by_their_names_and_reads_them_back() {
  let mut writer: DefinitionWriter = DefinitionWriter::new::<Door>();

  writer.write("states.closed.sound", "creak");
  writer.write("states.closed.hours", 1);
  writer.write("states.closed.moves.1.to", "opened");
  writer.write("states.opened.sound", "click");
  writer.write("states.opened.hours", 3);

  let mut text: String = String::new();

  writer.finish().write("a", &mut text);
  assert_eq!(load(&text, ""), load(DOOR, ""), "{text}");
}
