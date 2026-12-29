//! Step of the volumes: who enters and exits, across cells, loads and objects that go.

use std::sync::Arc;

use xrf_game_graph::LevelId;
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, PlacementKey};
use xrf_math::glam::Vec3;

use crate::level::level_volume::LevelVolume;
use crate::level::level_volumes::LevelVolumes;
use crate::level::volume_index::VolumeIndex;
use crate::occupancy::volume_event::VolumeEvent;
use crate::occupancy::volume_event_kind::VolumeEventKind;
use crate::occupancy::volume_occupants::VolumeOccupants;
use crate::shape::volume_shape::VolumeShape;
use crate::system::volumes::Volumes;
use crate::system::volumes_context::VolumesContext;

fn key(name: &str) -> PlacementKey {
  PlacementKey::new(None, name).expect("a key")
}

struct Scene {
  objects: ObjectRegistry,
  index: VolumeIndex,
  occupants: VolumeOccupants,
}

impl Scene {
  /// Creates a yard of 30 m around the origin and a house of 5 m at 20 m along x, part of it in the yard.
  fn new() -> Self {
    let create = |name: &str, center: Vec3, radius: f32| LevelVolume {
      placement: key(name),
      shapes: vec![VolumeShape::Sphere { center, radius }],
    };

    Self {
      objects: ObjectRegistry::default(),
      index: VolumeIndex::new(Arc::new(LevelVolumes::new(vec![
        create("yard", Vec3::ZERO, 30.0),
        create("house", Vec3::new(28.0, 0.0, 0.0), 5.0),
      ]))),
      occupants: VolumeOccupants::default(),
    }
  }

  fn add(&mut self, name: &str, entity: &str, placement: Option<PlacementKey>) -> ObjectId {
    let record: ObjectRecord = ObjectRecord {
      entity: EntityName::new(entity),
      name: String::from(name),
      position: Vec3::ZERO,
      direction: Vec3::ZERO,
      game_vertex: None,
      placement,
      story_id: None,
      switching: ObjectSwitching::ByDistance,
      is_level_scoped: false,
    };

    self
      .objects
      .create(record, Some(LevelId::new(0, "shore")))
      .expect("an id")
  }

  /// Steps with `creature` alone at `x` along the x axis, and returns what is told: `+yard`, `-house`.
  fn step_at(&mut self, creature: ObjectId, x: f32) -> Vec<String> {
    let mut place = self.objects.get_place(creature).expect("a place");

    place.position = Vec3::new(x, 0.0, 0.0);
    assert!(self.objects.move_to(creature, place));

    self.step(&[creature])
  }

  fn step(&mut self, creatures: &[ObjectId]) -> Vec<String> {
    let mut events: Vec<VolumeEvent> = Vec::new();

    Volumes::step(VolumesContext {
      index: &mut self.index,
      occupants: &mut self.occupants,
      objects: &self.objects,
      creatures: &mut creatures.iter().copied(),
      events: &mut events,
    });

    events
      .iter()
      .map(|told| {
        let name: &str = self
          .objects
          .get_records()
          .get(told.volume)
          .map_or("gone", |record| &record.name);

        match told.kind {
          VolumeEventKind::Entered => format!("+{name}"),
          VolumeEventKind::Exited => format!("-{name}"),
        }
      })
      .collect()
  }
}

#[test]
fn tells_once_of_each_volume_entered_and_exited() {
  let mut scene: Scene = Scene::new();

  scene.add("yard", "space_restrictor", Some(key("yard")));
  scene.add("house", "space_restrictor", Some(key("house")));

  let walker: ObjectId = scene.add("walker", "stalker", None);

  assert_eq!(scene.step_at(walker, -40.0), Vec::<String>::new());
  assert_eq!(scene.step_at(walker, -20.0), ["+yard"]);
  assert_eq!(scene.step_at(walker, 10.0), Vec::<String>::new());
  assert_eq!(scene.step_at(walker, 25.0), ["+house"]);
  assert_eq!(scene.occupants.list_volumes(walker).count(), 2);
  assert_eq!(scene.step_at(walker, 32.0), ["-yard"]);
  // Moved across in one step: what it left comes first.
  assert_eq!(scene.step_at(walker, 0.0), ["-house", "+yard"]);
  // Offline, as it is no longer among the creatures.
  assert_eq!(scene.step(&[]), ["-yard"]);
}

#[test]
fn leaves_out_a_volume_whose_object_is_not_there_or_is_gone() {
  let mut scene: Scene = Scene::new();
  let yard: ObjectId = scene.add("yard", "space_restrictor", Some(key("yard")));
  let walker: ObjectId = scene.add("walker", "stalker", None);

  // The house has no object in this game.
  assert_eq!(scene.step_at(walker, 28.0), ["+yard"]);

  scene.objects.release(yard);

  assert_eq!(scene.step(&[walker]), ["-gone"]);

  // A load brings the yard back under another id.
  scene.add("yard", "space_restrictor", Some(key("yard")));

  assert_eq!(scene.step(&[walker]), Vec::<String>::new());
  scene.index.forget_objects();
  assert_eq!(scene.step(&[walker]), ["+yard"]);
}
