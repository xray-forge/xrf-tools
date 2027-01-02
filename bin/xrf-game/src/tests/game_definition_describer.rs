//! Descriptions of kinds of definition, and what the documentation site writes from them, held against the loader.

use std::path::Path;

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_error::XrfResult;
use xrf_game_definition::{Definition, DefinitionKind, DefinitionKinds, DefinitionLoader};
use xrf_game_state::GameDefinitions;
use xrf_game_wire::{GameDefinitionKindDescription, GameDefinitionPartDescription, GameFieldShape};
use xrf_math::glam::Vec3;
use xrf_text::LineEndings;

use crate::description::game_definition_describer::GameDefinitionDescriber;

struct EffectKind;

impl DefinitionKind for EffectKind {
  const NAME: &'static str = "effect";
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
  place: Option<Vec3>,
}

#[test]
fn describes_a_part_two_fields_hold_once_with_both_its_paths() {
  let kinds: Vec<GameDefinitionKindDescription> =
    GameDefinitionDescriber::describe(&DefinitionKinds::default().with::<Effect>());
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

/// Loads one definition file as the game does and returns its issues.
fn load(path: &str, text: &str) -> Vec<String> {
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

  loader.finish().iter().map(ToString::to_string).collect()
}

/// Lists a line for each value of a part and of the parts in it, at its default or empty, as the site's template does.
fn list_lines(
  kind: &GameDefinitionKindDescription,
  part: &GameDefinitionPartDescription,
  owner: &str,
  held: &[&str],
) -> Vec<String> {
  let variants = part
    .variants
    .iter()
    .flat_map(|variants| variants.variants.iter().flat_map(|variant| &variant.fields));

  part
    .fields
    .iter()
    .chain(variants)
    .flat_map(|field| {
      let path: String = format!("{owner}{}", field.name);
      let value: String = format!(" = {}", field.default.as_deref().unwrap_or_default());

      let (name, path): (&str, String) = match &field.shape {
        GameFieldShape::Value { .. } | GameFieldShape::List { .. } => return vec![format!("{path}{value}")],
        GameFieldShape::NamedValues { .. } | GameFieldShape::ReferenceValues { .. } => {
          return vec![format!("{path}.my_name{value}")];
        }
        GameFieldShape::Part { part, .. } => (part, path),
        GameFieldShape::Records { part } => (part, format!("{path}.1")),
        GameFieldShape::Map { part } => (part, format!("{path}.my_name")),
      };

      // A part may hold itself.
      if held.contains(&name) {
        return Vec::new();
      }

      let part: &GameDefinitionPartDescription = kind
        .parts
        .iter()
        .find(|part| part.paths[0] == name)
        .unwrap_or_else(|| panic!("{} describes {name}", kind.name));

      list_lines(kind, part, &format!("{path}."), &[held, &[name]].concat())
    })
    .collect()
}

#[test]
fn the_loader_reads_every_path_the_description_names() {
  let kinds: Vec<GameDefinitionKindDescription> = GameDefinitionDescriber::describe(&GameDefinitions::list_kinds());

  assert!(!kinds.is_empty());

  for kind in &kinds {
    let name: &str = &kind.name;
    let lines: Vec<String> = list_lines(kind, &kind.parts[0], "", &[]);
    let unread: Vec<String> = load(name, &format!("[{name}.my_{name}]\n{}\n", lines.join("\n")))
      .into_iter()
      .filter(|issue| issue.contains("nothing reads it"))
      .collect();

    // A kind may be a name alone, such as an equip type.
    assert_eq!(lines.is_empty(), kind.parts[0].fields.is_empty(), "{name}");
    assert_eq!(unread, Vec::<String>::new(), "{name}");
  }

  // The words that this test looks for are the loader's.
  assert!(
    load("fact", "[fact.my_fact]\nnot_a_field = 1\n")
      .iter()
      .any(|issue| issue.contains("nothing reads it"))
  );
}

/// Returns the definitions that the page `path` of the documentation site shows, all together.
fn read_examples(path: &str) -> XrfResult<String> {
  let page: String = LineEndings::normalize(&xrf_fs::read_to_string(
    Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../../packages/xrf-docs/pages")
      .join(path),
  )?);
  let examples: Vec<&str> = page
    .split("```ltx\n")
    .skip(1)
    .filter_map(|rest| rest.split("```").next())
    .collect();

  assert!(!examples.is_empty(), "{path}");

  Ok(examples.join("\n"))
}

#[test]
fn the_guide_to_scripting_has_examples_that_load() -> XrfResult {
  let examples: String = read_examples("game/scripting/index.md")?;

  assert_eq!(
    load(
      "my_rules.ltx",
      &format!(
        "{examples}\n[item.medkit]\ntype = consumable\nweight = 0.1\ncost = 100\n[entity.medkit]\nitem = medkit\n"
      )
    ),
    Vec::<String>::new()
  );

  Ok(())
}

#[test]
fn the_guide_to_quests_has_examples_that_load() -> XrfResult {
  let examples: String = read_examples("game/scripting/quests.md")?;
  let (quests, patch): (&str, &str) = examples.split_once("![quest.fetch]").expect("the patch of a mod");
  let items: &str = "[item.medkit]\ntype = consumable\nweight = 0.1\ncost = 100\n[entity.medkit]\nitem = medkit\n\
                     [item.old_key]\ntype = consumable\nweight = 0.1\ncost = 1\n[entity.old_key]\nitem = old_key\n";

  assert_eq!(
    load("my_quests.ltx", &format!("{quests}\n{items}")),
    Vec::<String>::new()
  );
  assert_eq!(
    load(
      "my_quests.ltx",
      &format!(
        "{quests}\n[quest.fetch.former]\n{}\n{items}",
        patch.trim().trim_start_matches("former.")
      )
    ),
    Vec::<String>::new()
  );

  Ok(())
}

#[test]
fn the_guide_to_definitions_has_an_example_that_loads() -> XrfResult {
  let example: String = read_examples("game/definitions/index.md")?;

  // The vest names a damage type and an equip type of the game that it is added to.
  let game: &str = "[damage_type.burn]\norder = 1\narmor = flat\npush.rule = none\n[equip_type.outfit]\n\
                    [slot.outfit]\norder = 1\ntakes = outfit\nworn_share = full\n";

  assert_eq!(load("my_vest.ltx", &format!("{example}\n{game}")), Vec::<String>::new());

  Ok(())
}

#[test]
fn describes_a_kind_that_only_a_schema_declares() {
  let kinds: Vec<GameDefinitionKindDescription> = GameDefinitionDescriber::describe(&GameDefinitions::list_kinds());
  let names: Vec<&str> = kinds.iter().map(|kind| kind.name.as_str()).collect();
  let rule: &GameDefinitionKindDescription = kinds
    .iter()
    .find(|kind| kind.name == "sound_rule")
    .expect("the kind of the rules");
  let find = |name: &str| {
    rule.parts[0]
      .fields
      .iter()
      .find(|field| field.name == name)
      .unwrap_or_else(|| panic!("the field {name}"))
  };

  assert!(names.is_sorted(), "{names:?}");
  assert!(names.contains(&"sound_preset"));
  assert!(matches!(&find("files").shape, GameFieldShape::List { value } if value.schema["type"] == "string"));
  assert!(
    matches!(&find("preset").shape, GameFieldShape::Value { value } if value.reference.as_deref() == Some("sound_preset"))
  );
  assert!(matches!(&find("volume").shape, GameFieldShape::Value { value } if value.schema["minimum"] == 0.0));
}

#[test]
fn describes_the_parts_of_a_kind_that_only_a_schema_declares() {
  let kinds: Vec<GameDefinitionKindDescription> = GameDefinitionDescriber::describe(&GameDefinitions::list_kinds());
  let find_parts = |kind: &str| -> &[GameDefinitionPartDescription] {
    &kinds.iter().find(|it| it.name == kind).expect("the kind").parts
  };
  let find_shape = |part: &GameDefinitionPartDescription, name: &str| {
    part
      .fields
      .iter()
      .find(|field| field.name == name)
      .unwrap_or_else(|| panic!("the field {name}"))
      .shape
      .clone()
  };
  let list_paths = |kind: &str| -> Vec<String> { find_parts(kind).iter().map(|part| part.paths[0].clone()).collect() };

  assert_eq!(list_paths("rig"), ["", "bones", "bones.name.joint"]);
  assert_eq!(list_paths("clip_set"), ["", "clips", "clips.name.marks"]);
  assert_eq!(list_paths("model"), ["", "material_remaps", "provenance"]);

  let rig: &[GameDefinitionPartDescription] = find_parts("rig");

  assert_eq!(
    find_shape(&rig[0], "bones"),
    GameFieldShape::Map {
      part: String::from("bones")
    }
  );
  assert!(
    matches!(find_shape(&rig[0], "masks"), GameFieldShape::NamedValues { value } if value.schema["items"]["type"] == "string")
  );
  assert!(matches!(find_shape(&rig[2], "kind"), GameFieldShape::Value { value }
    if !value.words.is_empty() && value.words.iter().all(|word| !word.about.is_empty())));
  assert_eq!(
    find_shape(&find_parts("model")[0], "provenance"),
    GameFieldShape::Part {
      part: String::from("provenance"),
      is_optional: false
    }
  );
}
