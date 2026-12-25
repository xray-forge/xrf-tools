//! The pages and templates written of the kinds a loader read.

use crate::documentation::definition_document::DefinitionDocument;
use crate::documentation::definition_documentation::DefinitionDocumentation;
use crate::load::definition_loader::DefinitionLoader;
use crate::tests::fixtures::{Effect, Weapon, load};

/// Writes both kinds' documentation and returns the file at `path`.
fn write(path: &str) -> String {
  let mut loader: DefinitionLoader = DefinitionLoader::new(&[]);

  loader.read::<Weapon>();
  loader.read::<Effect>();

  DefinitionDocumentation::write("# Definitions\n", &loader.list_kinds())
    .into_iter()
    .find(|document| document.path == path)
    .map(|DefinitionDocument { text, .. }| text)
    .expect("a document")
}

#[test]
fn the_index_links_every_kind_read_to_its_page_and_template() {
  let index: String = write("index.md");

  assert!(index.starts_with("# Definitions\n\n## Kinds\n\n| Kind |"), "{index}");

  for row in [
    "| [effect](effect.md) | An effect. | [templates/effect.ltx](templates/effect.ltx) |\n",
    "| [weapon](weapon.md) | A firearm. | [templates/weapon.ltx](templates/weapon.ltx) |\n",
  ] {
    assert!(index.contains(row), "{index}");
  }
}

#[test]
fn a_page_says_of_each_field_what_it_takes_and_what_leaving_it_out_means() {
  let page: String = write("weapon.md");

  for line in [
    "| `fire` | [fields](#fire) | **required** | How it fires. |",
    "| `sway` | [fields](#sway) | none | How steady it is; without one it never sways. |",
    "| `hud_scale` | number above 0 to 2 | `1.0` | Its size in the hands. |",
    "| `on_hit` | name of [effect](effect.md) | none | The effect of its hits. |",
    "[weapon.<name>.fire]",
    "| `rate` | number above 0 to 6000, in rounds a minute | **required** | How fast it fires. |",
    "| `modes` | list of: a word below | none | The modes it switches between, in order. |",
    "- `automatic`: As many as it is held for.",
  ] {
    assert!(page.lines().any(|written| written == line), "{line}\n{page}");
  }
}

#[test]
fn a_template_leaves_empty_what_is_required_and_comments_the_rest_at_its_default() {
  assert_eq!(
    write("templates/weapon.ltx"),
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

#[test]
fn a_template_filled_in_loads() {
  let text: String = write("templates/weapon.ltx").replace("fire.rate =", "fire.rate = 570");

  assert!(load(&text).issues.is_empty(), "{:?}", load(&text).lines());
  assert_eq!(load(&text).weapons["my_weapon"].fire.rate, 570.0);
}
