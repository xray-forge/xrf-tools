//! Groups of drawn spawn objects: category, release, and detector-hidden artefacts.

use xray_spawn::{AlifeObject, AlifeObjectInherited, ClsId};
use xrf_collections::HashMap;
use xrf_level_source::fixtures::{new_artefact, new_item_base, new_object};
use xrf_level_source::{LevelSpawn, LevelSpawnRelease};
use xrf_ltx::Ltx;
use xrf_world::{WorldLevelSpawn, WorldSpawnCategory, WorldSpawnGroup};

use crate::spawn::LevelSpawnRender;

fn new_item(name: &str, section: &str) -> AlifeObject {
  new_object(
    name,
    section,
    ClsId::SFood,
    AlifeObjectInherited::CseAlifeItem(Box::new(new_item_base("dynamics\\artefacts\\af_medusa"))),
  )
}

fn sections() -> Ltx {
  Ltx::read_from_str(
    r"
[af_base]
can_be_controlled = true
af_rank = 1

[af_medusa]:af_base

[af_junk]:af_base
af_rank = 0
",
  )
  .and_then(Ltx::into_inherited)
  .expect("the sections to parse and inherit")
}

fn new_spawn() -> LevelSpawn {
  LevelSpawn {
    arrivals: Vec::new(),
    objects: vec![
      new_artefact("ranked", "af_medusa"),
      new_artefact("junk", "af_junk"),
      new_item("item", "af_medusa"),
      new_artefact("released", "af_medusa"),
    ],
    releases: HashMap::from([(3, LevelSpawnRelease::RemoveObjects)]),
  }
}

fn list_groups(spawn: &WorldLevelSpawn) -> Vec<WorldSpawnGroup> {
  spawn.objects.iter().map(|object| object.group).collect()
}

#[test]
fn marks_the_artefacts_their_sections_hide_until_detected_released_or_kept() {
  let ltx: Ltx = sections();
  let items: WorldSpawnGroup = WorldSpawnCategory::Items.into();
  let hidden: WorldSpawnGroup = WorldSpawnGroup {
    is_detector_hidden: true,
    ..items
  };

  assert_eq!(
    list_groups(&LevelSpawnRender::get(&new_spawn(), Some(&ltx))),
    [
      hidden,
      items,
      items,
      WorldSpawnGroup {
        is_released: true,
        ..hidden
      },
    ]
  );
}

#[test]
fn marks_no_artefact_without_the_configs_to_read_its_section() {
  let items: WorldSpawnGroup = WorldSpawnCategory::Items.into();

  assert_eq!(
    list_groups(&LevelSpawnRender::get(&new_spawn(), None)),
    [
      items,
      items,
      items,
      WorldSpawnGroup {
        is_released: true,
        ..items
      },
    ]
  );
}
