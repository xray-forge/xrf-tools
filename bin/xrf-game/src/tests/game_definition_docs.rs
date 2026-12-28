//! Pages and templates written for kinds of definition: for two shaped like the game's, and for the game's own.

use xrf_fs::GeneratedFile;
use xrf_game_definition::{
  Definition, DefinitionChoice, DefinitionIssue, DefinitionKind, DefinitionKinds, DefinitionLayer, DefinitionLoader,
  DefinitionReference, DefinitionSource,
};
use xrf_game_state::GameDefinitions;
use xrf_game_wire::{GameDefinitionKindDescription, GameFieldShape};

use crate::description::game_definition_describer::GameDefinitionDescriber;
use crate::docs::definition::game_definition_docs::GameDefinitionDocs;

struct WeaponKind;

impl DefinitionKind for WeaponKind {
  const NAME: &'static str = "weapon";
}

struct EffectKind;

impl DefinitionKind for EffectKind {
  const NAME: &'static str = "effect";
}

/// A firearm.
#[derive(Definition)]
#[definition(kind = WeaponKind)]
#[expect(dead_code, reason = "only its declaration is read")]
struct Weapon {
  /// How it fires.
  fire: WeaponFire,
  /// How steady it is; without one it never sways.
  sway: Option<WeaponSway>,
  /// Its size in the hands.
  #[field(default = 1.0, above = 0, max = 2)]
  hud_scale: f32,
  /// The effect of its hits.
  on_hit: Option<DefinitionReference<EffectKind>>,
}

/// How a firearm fires.
#[derive(Definition)]
#[expect(dead_code, reason = "only its declaration is read")]
struct WeaponFire {
  /// How fast it fires.
  #[field(above = 0, max = 6000, unit = "rounds a minute")]
  rate: f32,
  /// The modes it switches between, in order.
  modes: Vec<FireMode>,
}

/// How a firearm sways.
#[derive(Definition)]
#[expect(dead_code, reason = "only its declaration is read")]
struct WeaponSway {
  /// How far.
  #[field(min = 0, max = 0.1)]
  amplitude: f32,
}

/// Rounds fired by one trigger pull.
#[derive(DefinitionChoice)]
enum FireMode {
  /// One.
  Single,
  /// As many as it is held for.
  Automatic,
}

/// An effect.
#[derive(Definition)]
#[definition(kind = EffectKind)]
#[expect(dead_code, reason = "only its declaration is read")]
struct Effect {
  /// What it changes at once.
  first: Option<EffectChange>,
  /// What it changes later, in order.
  changes: Vec<EffectChange>,
}

/// One change of an effect.
#[derive(Definition)]
#[expect(dead_code, reason = "only its declaration is read")]
struct EffectChange {
  /// The attribute changed.
  attribute: String,
  /// Where it is felt.
  #[field(min = -1, max = 1)]
  place: Option<xrf_math::glam::Vec3>,
}

fn describe() -> Vec<GameDefinitionKindDescription> {
  let kinds: DefinitionKinds = DefinitionKinds::default().with::<Weapon>().with::<Effect>();

  GameDefinitionDescriber::describe(&kinds.list())
}

fn write(path: &str) -> String {
  GameDefinitionDocs::list(&describe())
    .into_iter()
    .find(|file| file.path == path)
    .map(|GeneratedFile { text, .. }| text)
    .expect("a file")
}

#[test]
fn describes_a_part_two_fields_hold_once_with_both_its_paths() {
  let kinds: Vec<GameDefinitionKindDescription> = describe();
  let effect: &GameDefinitionKindDescription = &kinds[0];

  assert_eq!(effect.name, "effect");
  assert_eq!(
    effect
      .parts
      .iter()
      .map(|part| part.paths.as_slice())
      .collect::<Vec<_>>(),
    [
      vec![String::new()],
      vec![String::from("first"), String::from("changes")]
    ]
  );
  assert_eq!(
    effect.parts[0].fields[1].shape,
    GameFieldShape::Records {
      part: String::from("first"),
    }
  );
}

#[test]
fn a_page_of_a_shared_part_names_every_path_that_holds_it() {
  let page: String = write("definitions/effect.md");

  for text in [
    "### `first` {#first}\n\nDefault: none. Takes: [fields](#first-fields).\n\nWhat it changes at once.\n",
    "### `changes` {#changes}\n\nDefault: none. Takes: [records](#first-fields).\n\nWhat it changes later, in order.\n",
    "## Fields of `first` {#first-fields}\n\nOne change of an effect.\n",
    "\nThe same fields are written under `first` and `changes`.\n",
    "### `first.place` {#first.place}\n\nDefault: none. Takes: three numbers split by commas, each from -1 to 1.\n",
  ] {
    assert!(page.contains(text), "{text}\n{page}");
  }
}

#[test]
fn the_index_links_every_kind_read_to_its_page() {
  let index: String = write("definitions/index.md");

  for row in [
    "| [`effect`](./effect.md) | An effect. |\n",
    "| [`weapon`](./weapon.md) | A firearm. |\n",
  ] {
    assert!(index.contains(row), "{index}");
  }
}

#[test]
fn a_page_says_of_each_field_what_it_takes_and_what_leaving_it_out_means() {
  let page: String = write("definitions/weapon.md");

  for text in [
    "### `fire` {#fire}\n\nRequired. Takes: [fields](#fire-fields).\n\nHow it fires.\n",
    "### `sway` {#sway}\n\nDefault: none. Takes: [fields](#sway-fields).\n",
    "### `hud_scale` {#hud_scale}\n\nDefault: `1.0`. Takes: number above 0 to 2.\n",
    "### `on_hit` {#on_hit}\n\nDefault: none. Takes: name of [`effect`](./effect.md).\n",
    "### `fire.rate` {#fire.rate}\n\nRequired. Takes: number above 0 to 6000, in rounds a minute.\n",
    "### `fire.modes` {#fire.modes}\n\nDefault: none. Takes: list of: `single`, `automatic`.\n\nThe modes it \
     switches between, in order.\n\nValues:\n\n- `single`: One.\n- `automatic`: As many as it is held for.\n",
  ] {
    assert!(page.contains(text), "{text}\n{page}");
  }

  assert!(!page.contains("| Field |"), "a page of seven fields has no index");
}

#[test]
fn a_template_leaves_empty_what_is_required_and_comments_the_rest_at_its_default() {
  assert_eq!(
    read_template(&write("definitions/weapon.md")),
    "\
; A firearm.

[weapon.my_weapon]

; --- fire: How it fires.

; How fast it fires.
; Takes number above 0 to 6000, in rounds a minute. Required.
fire.rate =

; The modes it switches between, in order.
; Takes one word; several are split by commas.
; Words: single, automatic.
; fire.modes =

; --- sway: How steady it is; without one it never sways.

; How far.
; Takes number from 0 to 0.1. Required where sway is written.
; sway.amplitude =

; Its size in the hands.
; Takes number above 0 to 2.
; hud_scale = 1.0

; The effect of its hits.
; Takes name of effect.
; on_hit =
"
  );
}

fn read_template(page: &str) -> &str {
  page
    .split("::: details Every field of the kind\n```ltx\n")
    .nth(1)
    .and_then(|rest| rest.split("```\n:::").next())
    .expect("a template")
}

/// Allows only issues of empty fields, whose lines it returns, and those of a definition as a whole that does nothing
/// yet, at its header.
fn read_left_empty(path: &str, text: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from(path),
        bytes: text.as_bytes().to_vec(),
      }],
    }],
  );

  GameDefinitions::read(&mut loader, None);

  loader
    .finish()
    .iter()
    .filter(|issue| {
      let issue: String = issue.to_string();

      !text.lines().enumerate().any(|(index, line)| {
        let place: String = format!("{path}:{}", index + 1);

        line.starts_with('[')
          && line.matches('.').count() == 1
          && (issue.starts_with(&format!("{place}: warning"))
            || issue.starts_with(&format!("{place}: failure: {line}:")))
      })
    })
    .map(|issue: &DefinitionIssue| {
      let line: Option<&str> = text
        .lines()
        .enumerate()
        .find(|(index, _)| issue.to_string().starts_with(&format!("{path}:{}: failure", index + 1)))
        .map(|(_, line)| line);

      line
        .filter(|line| line.ends_with(" ="))
        .map(String::from)
        .unwrap_or_else(|| panic!("{issue}"))
    })
    .collect()
}

/// Templates must not name a field the game no longer reads.
#[test]
fn reads_every_field_the_template_of_each_kind_writes() {
  let files: Vec<GeneratedFile> = GameDefinitionDocs::list(&GameDefinitionDescriber::describe(
    &GameDefinitions::list_kinds().list(),
  ));
  let pages: Vec<&GeneratedFile> = files
    .iter()
    .filter(|file| file.path != "definitions/index.md")
    .collect();

  assert_eq!(pages.len(), 18);

  for GeneratedFile { path, text } in pages {
    let text: &str = read_template(text);
    let required: Vec<&str> = text
      .lines()
      .filter(|line| !line.starts_with(';') && line.ends_with(" ="))
      .collect();
    let followers = text.lines().skip(1).chain([""]);
    let offered: String = text
      .lines()
      .zip(followers)
      .map(|(line, next)| {
        let field: &str = line.trim_start_matches("; ");

        match field.split_once(" =") {
          // A field ends its comment: a wrapped line of its help may start as one does.
          Some((name, _)) if !name.contains(' ') && next.is_empty() => format!("{field}\n"),
          _ => format!("{line}\n"),
        }
      })
      .collect();

    assert_eq!(read_left_empty(path, text), required, "{path}");
    read_left_empty(path, &offered);
  }
}
