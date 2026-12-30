//! Values under the names of definitions: their reading, their references, their refusals and their writing.

use crate::Definition;
use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::read::definition_reference_map::DefinitionReferenceMap;
use crate::schema::definition_kind::DefinitionKind;
use crate::source::definition_layer::DefinitionLayer;
use crate::tests::fixtures::{BASE, Effect, EffectKind, MOD, RIFLE, layer};
use crate::write::definition_writer::DefinitionWriter;

struct CloakKind;

impl DefinitionKind for CloakKind {
  const NAME: &'static str = "cloak";
}

/// A cloak.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = CloakKind)]
struct Cloak {
  /// How much of each effect passes.
  #[field(min = 0)]
  passes: DefinitionReferenceMap<EffectKind, f32>,
}

/// Loads the cloak `a` from `layers`, with every issue but those of the kind it leaves unread as a line.
fn load(layers: &[DefinitionLayer]) -> (Option<Cloak>, Vec<String>) {
  let mut loader: DefinitionLoader =
    DefinitionLoader::new(DefinitionKinds::default().with::<Cloak>().with::<Effect>(), layers);
  let cloak: Option<Cloak> = loader.read().remove("a");

  (cloak, loader.finish().iter().map(ToString::to_string).collect())
}

/// Effects that a cloak may name, one with a dot in its name.
fn effects() -> String {
  let (_, effects) = RIFLE.split_once("[effect.bleeding]").expect("the effects");

  format!("[effect.bleeding]{effects}\n[effect.my_mod.frost]\nkind = timed\n")
}

#[test]
fn reads_values_by_the_names_of_definitions_and_patches_one() {
  let base: String = format!("[cloak.a.passes]\nbleeding = 0.5\nmy_mod.frost = 0.25\n{}", effects());
  let patch: &str = "![cloak.a]\npasses.burning = 0\n!passes.bleeding\n";
  let (cloak, issues) = load(&[layer(&[(BASE, &base)]), layer(&[(MOD, patch)])]);
  let passes: DefinitionReferenceMap<EffectKind, f32> = cloak.expect("the cloak").passes;

  assert_eq!(issues, [""; 0]);
  assert_eq!(
    passes.iter().collect::<Vec<_>>(),
    [("burning", &0.0), ("my_mod.frost", &0.25)]
  );
  assert_eq!(
    (passes.get("my_mod.frost"), passes.get("bleeding")),
    (Some(&0.25), None)
  );
}

#[test]
fn refuses_a_name_that_nothing_declares_and_a_value_out_of_bounds() {
  for (line, expected) in [
    (
      "passes.bleding = 1",
      "failure: [cloak.a] passes.bleding: nothing declares [effect.bleding]; did you mean 'bleeding'?",
    ),
    (
      "passes.bleeding = -1",
      "failure: [cloak.a] passes.bleeding: is -1, and takes a number from 0",
    ),
    (
      "passes = 1",
      "failure: [cloak.a] passes: holds values, each under the name of a definition, not one",
    ),
  ] {
    let issues: Vec<String> = load(&[layer(&[(BASE, &format!("[cloak.a]\n{line}\n{}", effects()))])]).1;

    assert_eq!(issues, [format!("base.ltx:2: {expected}")], "{line}");
  }
}

#[test]
fn writes_values_by_their_names_and_reads_them_back() {
  let mut writer: DefinitionWriter = DefinitionWriter::new::<Cloak>();

  writer.start_part("passes");
  writer.write("bleeding", 1);
  writer.write("my_mod.frost", 0.5);

  let mut text: String = String::new();

  writer.finish().write("a", &mut text);
  text.push_str(&effects());

  let (cloak, issues) = load(&[layer(&[(BASE, &text)])]);

  assert_eq!(issues, [""; 0], "{text}");
  assert_eq!(cloak.expect("the cloak").passes.iter().count(), 2);
}
