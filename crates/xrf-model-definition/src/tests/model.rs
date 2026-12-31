use crate::model::{MaterialRemap, ModelDefinition, ModelProvenance};
use crate::rig::{RigBone, RigDefinition};
use crate::tests::fixtures::check;
use crate::write::definition_text::DefinitionText;

#[test]
fn writes_a_model_that_names_its_rig_and_its_clips() {
  let mut text: DefinitionText = DefinitionText::default();

  ModelDefinition {
    source: String::from("models\\weapons\\ak74.glb"),
    material_remaps: vec![MaterialRemap {
      from: String::from("wpn\\ak74\\models.model"),
      to: String::from("wpn\\ak74 gold\\models.model"),
    }],
    rig: Some(String::from("weapons.ak74")),
    clip_sets: vec![String::from("weapons.ak74_fire"), String::from("weapons.shared")],
    distant_model: Some(String::from("weapons.ak74")),
    provenance: ModelProvenance {
      source: Some(String::from("x:\\ak74.object")),
      edited: Some(String::from("2008-01-29")),
      ..ModelProvenance::default()
    },
  }
  .write("weapons.ak74", &mut text);

  assert_eq!(
    text.clone().into_string(),
    r"[model.weapons.ak74]
source = models\weapons\ak74.glb
material_remaps.1 = { from = wpn\ak74\models.model, to = wpn\ak74 gold\models.model }
rig = weapons.ak74
clip_sets = [weapons.ak74_fire, weapons.shared]
distant_model = weapons.ak74

[model.weapons.ak74.provenance]
source = x:\ak74.object
edited = 2008-01-29
"
  );

  RigDefinition {
    bones: vec![RigBone {
      name: String::from("wpn_body"),
      ..RigBone::default()
    }],
    ..RigDefinition::default()
  }
  .write("weapons.ak74", &mut text);

  assert_eq!(check(text), Vec::<String>::new());
}

#[test]
fn a_model_of_a_file_alone_writes_nothing_else() {
  let mut text: DefinitionText = DefinitionText::default();

  ModelDefinition {
    source: String::from("crate.glb"),
    ..ModelDefinition::default()
  }
  .write("crate", &mut text);

  assert_eq!(text.into_string(), "[model.crate]\nsource = crate.glb\n");
}
