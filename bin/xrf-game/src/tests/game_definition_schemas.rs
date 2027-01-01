//! LTX schemas of the kinds of definition, and the files written of them.

use xrf_collections::BTreeMap;
use xrf_definition::DefinitionKindParts;
use xrf_game_definition::{
  Definition, DefinitionChoice, DefinitionKind, DefinitionKindSchema, DefinitionKinds, DefinitionNamedValues,
  DefinitionReference, DefinitionReferenceMap,
};
use xrf_game_inventory::ItemUses;
use xrf_game_state::GameDefinitions;
use xrf_ltx::Ltx;
use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaReading, LtxSchemaSet, LtxSchemaWriter};
use xrf_math::glam::Vec3;

use crate::description::game_definition_schema_describer::GameDefinitionSchemaDescriber;
use crate::description::game_definition_schema_files::GameDefinitionSchemaFiles;
use crate::description::game_definition_schema_part::GameDefinitionSchemaPart;

struct TreeKind;

impl DefinitionKind for TreeKind {
  const NAME: &'static str = "tree";
}

/// A tree.
#[derive(Definition)]
#[definition(kind = TreeKind)]
#[expect(dead_code, reason = "only its declaration is read")]
#[expect(clippy::use_self, reason = "the derive expands to a static, which has no `Self`")]
struct Tree {
  /// Its trunk.
  trunk: TreeTrunk,
  /// Its roots, each as a tree.
  roots: Vec<Tree>,
  /// Its lowest branch.
  lowest: Option<TreeBranchDefinition>,
}

/// A trunk.
#[derive(Definition)]
#[expect(dead_code, reason = "only its declaration is read")]
struct TreeTrunk {
  /// Its age.
  #[field(max = 200, unit = "years")]
  age: u8,
  /// Where it leans.
  #[field(default = "0, 1, 0")]
  lean: Vec3,
}

/// A branch.
#[derive(Definition)]
#[expect(dead_code, reason = "only its declaration is read")]
#[expect(clippy::use_self, reason = "the derive expands to a static, which has no `Self`")]
struct TreeBranchDefinition {
  /// Its own branches.
  branches: Vec<TreeBranchDefinition>,
}

#[test]
fn describes_each_part_once_though_a_kind_holds_itself() {
  let kinds: Vec<DefinitionKindSchema> = DefinitionKinds::default().with::<Tree>().list();

  assert_eq!(
    LtxSchemaWriter::write(&GameDefinitionSchemaDescriber::describe(&kinds[0])),
    r#"[$tree]
@kind = tree
@description = "A tree."
trunk = $tree.trunk
trunk.description = "Its trunk."
roots = ?$tree[]
roots.description = "Its roots, each as a tree."
lowest = ?$tree.branch
lowest.description = "Its lowest branch."

[$tree.branch]
@description = "A branch."
branches = ?$tree.branch[]
branches.description = "Its own branches."

[$tree.trunk]
@description = "A trunk."
age = { type = u8, maximum = 200, unit = "years" }
age.description = "Its age."
lean = { type = vector, default = [0, 1, 0] }
lean.description = "Where it leans."
"#
  );
}

struct GardenKind;

impl DefinitionKind for GardenKind {
  const NAME: &'static str = "garden";
}

/// Soil of a garden.
#[derive(Clone, Copy, Debug, DefinitionChoice)]
enum Soil {
  /// Holds water.
  Clay,
  /// Lets it through.
  Sand,
}

/// A garden.
#[derive(Definition)]
#[definition(kind = GardenKind)]
#[expect(dead_code, reason = "only its declaration is read")]
struct Garden {
  /// Its soil.
  #[field(default = "clay")]
  soil: Soil,
  /// Its rows.
  #[field(above = 0, max = 40, unit = "metres")]
  rows: Vec<f32>,
  /// Its oldest tree.
  oldest: DefinitionReference<TreeKind>,
  /// Fruit of each tree.
  fruit: DefinitionReferenceMap<TreeKind, u16>,
  /// Heights by name.
  heights: DefinitionNamedValues<i32>,
  /// Its trunks by name.
  trunks: BTreeMap<String, TreeTrunk>,
  /// Uses of its gate.
  gate: ItemUses,
}

#[test]
fn describes_words_limits_references_and_maps() {
  let kinds: Vec<DefinitionKindSchema> = DefinitionKinds::default().with::<Garden>().list();
  let written: String = LtxSchemaWriter::write(&GameDefinitionSchemaDescriber::describe(&kinds[0]));

  assert_eq!(
    written.split("\n\n").next(),
    Some(
      r#"[$garden]
@kind = garden
@description = "A garden."
soil = { enum = [clay, sand], default = clay }
soil.description = "Its soil."
soil.enum_descriptions.clay = "Holds water."
soil.enum_descriptions.sand = "Lets it through."
rows = { items = { type = f32, exclusive_minimum = 0, maximum = 40, unit = "metres" }, optional = true }
rows.description = "Its rows."
oldest = { reference = $tree }
oldest.description = "Its oldest tree."
fruit = { keys = { reference = $tree }, values = u16, optional = true }
fruit.description = "Fruit of each tree."
heights = { values = i32, optional = true }
heights.description = "Heights by name."
trunks = { values = $garden.trunks, optional = true }
trunks.description = "Its trunks by name."
gate = { any_of = [{ type = u8, minimum = 1, maximum = 255 }, { enum = [unlimited] }] }
gate.description = "Uses of its gate."
gate.enum_descriptions.unlimited = "Unlimited uses, so the item is never spent""#
    )
  );
}

#[test]
fn a_word_that_adds_fields_maps_to_their_schema() {
  let kinds: Vec<DefinitionKindSchema> = GameDefinitions::list_kinds().list();
  let damage: &DefinitionKindSchema = kinds
    .iter()
    .find(|kind| kind.name == "damage_type")
    .expect("a kind with a push");
  let schemas: LtxSchemaSet = GameDefinitionSchemaDescriber::describe(damage);
  let mapping: Vec<(&str, &str)> = schemas.get("damage_type.push").expect("a part").fields["rule"]
    .mapping
    .iter()
    .map(|(word, schema)| (word.as_str(), schema.as_str()))
    .collect();

  // `none` moves nobody, so it adds no fields.
  assert_eq!(
    mapping,
    [
      ("blast", "damage_type.push.blast"),
      ("blow", "damage_type.push.blow"),
      ("shot", "damage_type.push.shot"),
    ]
  );
  assert_eq!(
    schemas
      .get("damage_type.push.blast")
      .expect("the fields of a word")
      .fields
      .keys()
      .collect::<Vec<_>>(),
    ["shove"]
  );
}

#[test]
fn the_files_read_back_as_the_schemas_of_every_kind() {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();
  let mut expected: LtxSchemaSet = LtxSchemaSet::default();

  for (name, text) in GameDefinitionSchemaFiles::list() {
    assert_eq!(
      Ltx::format_from_str(&text).expect("it parses"),
      text,
      "{name} is formatted"
    );

    reader.add_text(&name, &text);
  }

  for kind in GameDefinitions::list_kinds().list() {
    let described: LtxSchemaSet = GameDefinitionSchemaDescriber::describe(&kind);
    let parts: Vec<GameDefinitionSchemaPart> = GameDefinitionSchemaPart::list(&kind);
    let joined: usize = parts
      .iter()
      .flat_map(|part| &part.schema.variants)
      .flat_map(|variants| &variants.variants)
      .filter(|variant| !variant.schema.fields.is_empty())
      .count();

    // Two of one name would leave one schema of both.
    assert_eq!(described.iter().count(), parts.len() + joined, "{}", kind.name);

    for (name, schema) in described.iter() {
      expected.insert(name, schema.clone());
    }
  }

  for (name, schema) in GameDefinitions::list_kinds().get_schemas().iter() {
    expected.insert(name, schema.clone());
  }

  let LtxSchemaReading { schemas, issues } = reader.read();

  assert_eq!(
    issues.iter().map(ToString::to_string).collect::<Vec<_>>(),
    Vec::<String>::new()
  );
  assert_eq!(schemas, expected);
  assert_eq!(
    DefinitionKindParts::from(&schemas),
    GameDefinitions::list_kinds().collect_parts(),
    "a tool that reads the files reads definitions as the game does"
  );
}
