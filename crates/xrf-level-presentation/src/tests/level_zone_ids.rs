use std::sync::{Arc, Mutex};

use xray_spawn::{
  AlifeAnomalousZone, AlifeObject, AlifeObjectAbstract, AlifeObjectAnomalyZone, AlifeObjectCustomZone,
  AlifeObjectInherited, AlifeObjectSpaceRestrictor, ClsId, LastSpawnTime, SpawnId,
};
use xrf_collections::HashMap;
use xrf_level_source::LevelSpawn;
use xrf_level_source::fixtures::{new_abstract, new_object};
use xrf_ltx::Ltx;
use xrf_renderer_contract::RenderParticleSource;
use xrf_vfs::{XraySearch, XrayVfs};

use crate::parts::LevelParticlesPart;
use crate::sound::{LevelSoundEmitters, LevelSoundFileEntry, LevelSoundFiles};
use crate::spawn::LevelSpawnZones;

// A built spawn leaves `header.id` unassigned in every object, so only the spawn id tells two campfires apart.
fn new_campfire(spawn_id: SpawnId) -> AlifeObject {
  let mut object: AlifeObject = new_object(
    "campfire",
    "campfire",
    ClsId::ZCFire,
    AlifeObjectInherited::CseAlifeAnomalousZone(Box::new(AlifeAnomalousZone {
      base: AlifeObjectAnomalyZone {
        base: AlifeObjectCustomZone {
          base: AlifeObjectSpaceRestrictor {
            base: new_abstract(AlifeObjectAbstract::INVALID_STORY_ID),
            shape: Vec::new(),
            restrictor_type: 0,
          },
          max_power: 1.0,
          owner_id: u32::MAX,
          enabled_time: 0,
          disabled_time: 0,
          start_time_shift: 0,
        },
        offline_interactive_radius: 0.0,
        artefact_spawn_count: 0,
        artefact_position_offset: 0,
      },
      last_spawn_time: LastSpawnTime::Absent,
    })),
  );

  assert_eq!(object.header.id, u16::MAX);
  object.header.spawn_id = spawn_id;
  object
}

fn sections() -> Ltx {
  Ltx::read_from_str(
    r"
[campfire]
class = Z_CFIRE
idle_particles = explosions\campfire
disabled_particles = explosions\campfire_disabled
enabling_particles = explosions\campfire_enabled
idle_sound = ambient\fire2
",
  )
  .expect("the section to parse")
}

#[test]
fn knows_each_campfire_by_one_id_in_its_slow_mode_particles_and_sound() {
  let campfires: [SpawnId; 2] = [SpawnId(13376), SpawnId(13377)];
  let ltx: Ltx = sections();
  let search: XraySearch = XraySearch::new(Arc::new(XrayVfs::new()));
  let known: Mutex<HashMap<String, LevelSoundFileEntry>> = Mutex::new(HashMap::new());
  let files: LevelSoundFiles<'_> = LevelSoundFiles::new(&search, &known);
  let spawn: LevelSpawn = LevelSpawn {
    arrivals: Vec::new(),
    objects: campfires.map(new_campfire).to_vec(),
    releases: HashMap::new(),
  };

  let slowed: Vec<SpawnId> = LevelSpawnZones::list(&spawn).iter().map(|zone| zone.id).collect();
  let played: Vec<Option<SpawnId>> = spawn
    .list_kept()
    .map(|object| {
      let source: RenderParticleSource = LevelParticlesPart::place_zone(object, &ltx)
        .expect("the campfire to play its particles")
        .source;

      assert!(matches!(source, RenderParticleSource::Campfire { .. }));

      source.get_zone()
    })
    .collect();
  let heard: Vec<SpawnId> = spawn
    .list_kept()
    .map(|object| {
      LevelSoundEmitters::find_zone(object, &ltx, None, &files)
        .expect("the campfire to sound")
        .id
    })
    .collect();

  assert_eq!(slowed, campfires);
  assert_eq!(played, campfires.map(Some));
  assert_eq!(heard, campfires);
}
