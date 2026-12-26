//! Editing one field of a definition file.

use xrf_error::XrfResult;

use crate::Definition;
use crate::edit::definition_source_editor::DefinitionSourceEditor;
use crate::issue::definition_issues::DefinitionIssues;
use crate::load::definition_loader::DefinitionLoader;
use crate::read::definition_part::DefinitionPart;
use crate::schema::definition_kind::DefinitionKind;
use crate::schema::definition_kind_schema::DefinitionKindSchema;
use crate::source::definition_source::DefinitionSource;
use crate::tests::fixtures::{BASE, layer};
use crate::tree::definition_key::DefinitionKey;

struct LampKind;

impl DefinitionKind for LampKind {
  const NAME: &'static str = "lamp";
}

/// A lamp.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = LampKind)]
struct Lamp {
  /// Where it hangs.
  place: String,
  /// How bright it is.
  #[field(default = 1.0, min = 0, max = 5)]
  brightness: f32,
  /// Its shade; without one it has none.
  shade: Option<LampShade>,
  /// What hangs from it.
  charms: Vec<LampShade>,
}

/// A shade.
#[derive(Clone, Debug, Definition, PartialEq)]
struct LampShade {
  /// How wide it is.
  #[field(default = 0.5)]
  width: f32,
  /// How tall it is.
  #[field(default = 0.5)]
  height: f32,
  /// What is written on it.
  label: Option<String>,
}

const LAMPS: &str = "\u{feff}; every lamp\r\n\
  \r\n\
  [lamp.hall] ; the big one\r\n\
  place      = ceiling\r\n\
  brightness = 2.50 ; not too bright\r\n\
  \r\n\
  [lamp.hall.charms]\r\n\
  1.width = 1\r\n\
  2.width = 2 ; the wide one\r\n\
  \r\n\
  ; by the door\r\n\
  [lamp.porch]\r\n\
  place = wall\r\n\
  shade.width = 0.7\r\n";

fn list_kinds() -> [DefinitionKindSchema; 1] {
  [DefinitionKindSchema {
    name: LampKind::NAME,
    schema: Lamp::describe(),
  }]
}

fn key(name: &str) -> DefinitionKey {
  DefinitionKey {
    kind: String::from(LampKind::NAME),
    name: String::from(name),
  }
}

/// Applies a change to `text`, checking that it loads before and after.
fn edit(text: &str, change: impl FnOnce(&mut DefinitionSourceEditor<'_>) -> XrfResult) -> String {
  let kinds: [DefinitionKindSchema; 1] = list_kinds();
  let mut editor: DefinitionSourceEditor<'_> = open(text, &kinds).expect("the file reads");

  change(&mut editor).expect("the change is taken");

  let edited: String = String::from_utf8(editor.to_bytes()).expect("the file is text");
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[layer(&[(BASE, &edited)])]);

  loader.read::<Lamp>();

  let issues: DefinitionIssues = loader.finish();

  assert!(issues.is_empty(), "{issues:?} in:\n{edited}");

  edited
}

/// Returns the error of a refused change, checking that the text stayed the same.
fn refuse(text: &str, change: impl FnOnce(&mut DefinitionSourceEditor<'_>) -> XrfResult) -> String {
  let kinds: [DefinitionKindSchema; 1] = list_kinds();
  let mut editor: DefinitionSourceEditor<'_> = open(text, &kinds).expect("the file reads");
  let error: String = change(&mut editor).expect_err("the change is refused").to_string();

  assert_eq!(editor.to_bytes(), text.as_bytes(), "{error}");

  error
}

fn open<'a>(text: &str, kinds: &'a [DefinitionKindSchema]) -> XrfResult<DefinitionSourceEditor<'a>> {
  DefinitionSourceEditor::new(
    &DefinitionSource {
      path: String::from(BASE),
      bytes: text.as_bytes().to_vec(),
    },
    kinds,
  )
}

#[test]
fn changes_a_field_in_its_own_line_alone_wherever_its_path_is_parted() {
  assert_eq!(
    edit(LAMPS, |editor| {
      editor.set(&key("hall"), "brightness", "3")?;
      editor.set(&key("hall"), "charms.2.width", "4")?;
      editor.set(&key("porch"), "shade.width", "0.8")
    }),
    LAMPS
      .replace("2.50", "3")
      .replace("= 2 ;", "= 4 ;")
      .replace("0.7", "0.8")
  );
}

#[test]
fn adds_a_field_under_the_nearest_header_and_a_header_beside_its_definition() {
  assert_eq!(
    edit(LAMPS, |editor| {
      editor.set(&key("hall"), "shade.width", "0.9")?;
      editor.set(&key("hall"), "charms.3.height", "6")
    }),
    LAMPS
      .replace("bright\r\n", "bright\r\nshade.width = 0.9\r\n")
      .replace("wide one\r\n", "wide one\r\n3.height = 6\r\n")
  );

  // The list gets its own header, above the comment of the next definition.
  let parted: &str = "[lamp.hall.shade]\nwidth = 1\n\n; next\n[lamp.porch]\nplace = wall\n";
  let kinds: [DefinitionKindSchema; 1] = list_kinds();
  let mut editor: DefinitionSourceEditor<'_> = open(parted, &kinds).expect("the file reads");

  editor
    .set(&key("hall"), "charms.1.width", "2")
    .expect("the change is taken");

  assert_eq!(
    String::from_utf8(editor.to_bytes()).expect("the file is text"),
    "[lamp.hall.shade]\nwidth = 1\n\n[lamp.hall.charms]\n1.width = 2\n\n; next\n[lamp.porch]\nplace = wall\n"
  );
}

#[test]
fn takes_out_a_field_and_a_whole_part_with_its_header() {
  assert_eq!(
    edit(LAMPS, |editor| {
      editor.unset(&key("hall"), "brightness")?;
      editor.unset(&key("hall"), "charms")?;
      editor.unset(&key("porch"), "shade")?;
      editor.unset(&key("porch"), "brightness")
    }),
    LAMPS
      .replace("brightness = 2.50 ; not too bright\r\n", "")
      .replace(
        "[lamp.hall.charms]\r\n1.width = 1\r\n2.width = 2 ; the wide one\r\n\r\n",
        ""
      )
      .replace("shade.width = 0.7\r\n", "")
  );
}

#[test]
fn keeps_a_part_that_only_the_field_taken_out_says_is_there() {
  assert_eq!(
    edit(LAMPS, |editor| editor.unset(&key("porch"), "shade.width")),
    LAMPS.replace("0.7", "0.5")
  );
}

#[test]
fn keeps_a_definition_declared_whose_every_part_goes() {
  let kinds: [DefinitionKindSchema; 1] = list_kinds();
  let mut editor: DefinitionSourceEditor<'_> = open("[lamp.hall.shade]\nwidth = 1\n", &kinds).expect("the file reads");

  editor.unset(&key("hall"), "shade").expect("the change is taken");

  assert_eq!(editor.to_bytes(), b"[lamp.hall]\n");
}

#[test]
fn refuses_what_the_game_would_not_take_and_changes_nothing() {
  for (name, path, value, expected) in [
    ("cellar", "brightness", "1", "the file does not declare [lamp.cellar]"),
    (
      "hall",
      "brightnes",
      "1",
      "[lamp.hall] brightnes: nothing reads it; did you mean 'brightness'?",
    ),
    (
      "hall",
      "brightness",
      "6",
      "[lamp.hall] brightness: is 6, and takes a number from 0 to 5",
    ),
    (
      "hall",
      "brightness",
      "dim",
      "[lamp.hall] brightness: 'dim' is no number",
    ),
    ("hall", "place", "wall ; or not", "holds a comment the reader cuts"),
    (
      "hall",
      "charms.4.width",
      "1",
      "[lamp.hall] charms.4: the next record of the list is 3",
    ),
    (
      "hall",
      "charms.03.width",
      "1",
      "[lamp.hall] charms.03: the next record of the list is 3",
    ),
  ] {
    let error: String = refuse(LAMPS, |editor| editor.set(&key(name), path, value));

    assert!(error.contains(expected), "{expected}: {error}");
  }

  for (path, expected) in [
    ("place", "[lamp.hall] place: has no default, so it has to be written"),
    ("charms.1", "[lamp.hall] charms.1: stands before another record"),
    ("shad", "[lamp.hall] shad: nothing reads it; did you mean 'shade'?"),
  ] {
    let error: String = refuse(LAMPS, |editor| editor.unset(&key("hall"), path));

    assert!(error.contains(expected), "{expected}: {error}");
  }

  // No header is left behind.
  refuse("[lamp.hall.shade]\nwidth = 1\n", |editor| {
    editor.set(&key("hall"), "charms.1.label", "a ; b")
  });

  let error: String = open("[lamp.hall]\nplace = wall\n[lamp]\n", &list_kinds())
    .expect_err("the file does not read")
    .to_string();

  assert!(error.contains("base.ltx:3"), "{error}");
}
