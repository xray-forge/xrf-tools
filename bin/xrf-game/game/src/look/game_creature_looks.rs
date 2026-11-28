use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_ltx::Ltx;
use xrf_math::glam::Vec3;
use xrf_spawn::AlifeClass;

use crate::look::game_object_look::GameObjectLook;
use crate::look::game_squad_place::GameSquadPlace;

/// The looks of the creatures the game created during play, from their records' sections, not from a spawn packet. A
/// monster stands as its section's `visual` (`CSE_ALifeMonsterAbstract`'s `set_visual`). A stalker gets none: its
/// visual is its specific character's, which the simulation does not choose yet, and its section's own is only its
/// template's. No spawn group holds a creature, so it always stands. Its model is posed as the level's spawned models
/// are: its `idle` cycle's first frame, which monsters lack, so the bind pose.
///
/// A squad's members are created at one point and stand there until something moves them, so presentation draws them
/// spread in a ring round it, by each member's place in its squad: for display alone, never in the state.
pub(crate) struct GameCreatureLooks;

impl GameCreatureLooks {
  /// The key a creature's section names its model by.
  const VISUAL_KEY: &'static str = "visual";

  /// The extension a section may spell its visual with, which the model's name does not carry.
  const VISUAL_EXTENSION: &'static str = ".ogf";

  /// Metres between two neighbours of a squad's ring: wider than a stalker's arms held out in the bind pose (about
  /// 1.8 m) and a dog or a snork's length, so no two members stand in each other.
  pub(crate) const RING_SPACING: f32 = 2.0;

  /// A look for each monster `objects` holds that the game created, by its section in `sections`, one `Arc` a visual,
  /// spread round its squad's point; none for a monster whose section names no visual.
  pub(crate) fn list(objects: &ObjectRegistry, sections: &Ltx) -> Vec<GameObjectLook> {
    let places: HashMap<ObjectId, GameSquadPlace> = Self::find_squad_places(objects);
    let mut visuals: HashMap<&str, Arc<str>> = HashMap::new();

    objects
      .get_records()
      .iter()
      .filter(|(_, record)| record.spawn_id == ObjectRecord::NO_SPAWN_ID && Self::is_monster(record))
      .filter_map(|(id, record)| {
        let visual: &str = Self::find_visual(sections, &record.section)?;

        Some(GameObjectLook {
          id,
          visual: Arc::clone(visuals.entry(visual).or_insert_with(|| Arc::from(visual))),
          group: None,
          offset: places.get(&id).map_or(Vec3::ZERO, Self::get_ring_offset),
        })
      })
      .collect()
  }

  /// Each squad member's place in its squad, the commander first, as the groups table keeps them.
  fn find_squad_places(objects: &ObjectRegistry) -> HashMap<ObjectId, GameSquadPlace> {
    let mut places: HashMap<ObjectId, GameSquadPlace> = HashMap::new();

    for (_, group) in objects.get_groups().iter() {
      let count: usize = group.members.len();

      for (index, member) in group.members.iter().enumerate() {
        places.insert(*member, GameSquadPlace { index, count });
      }
    }

    places
  }

  /// Where a member at `place` is drawn from its squad's point, in the engine's space: evenly round a ring whose
  /// neighbours stand [`Self::RING_SPACING`] apart, on the point's own height; nothing for a squad of one.
  // todo: drop the ring once online AI places a squad's members where they stand.
  pub(crate) fn get_ring_offset(place: &GameSquadPlace) -> Vec3 {
    if place.count < 2 {
      return Vec3::ZERO;
    }

    let radius: f32 = Self::RING_SPACING / (2.0 * (PI / place.count as f32).sin());
    let angle: f32 = TAU * place.index as f32 / place.count as f32;

    Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin())
  }

  /// Whether `record` is a monster, by the server class its engine class makes.
  fn is_monster(record: &ObjectRecord) -> bool {
    matches!(
      AlifeClass::from_cls_id(&record.class),
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster
    )
  }

  /// The model `section` stands as, its extension dropped as the engine's model pool drops it; none where it names
  /// none.
  fn find_visual<'a>(sections: &'a Ltx, section: &str) -> Option<&'a str> {
    let visual: &str = sections.section(section)?.get(Self::VISUAL_KEY)?.trim();
    let stem: usize = visual.len().saturating_sub(Self::VISUAL_EXTENSION.len());
    let visual: &str = match (visual.get(..stem), visual.get(stem..)) {
      (Some(name), Some(extension)) if extension.eq_ignore_ascii_case(Self::VISUAL_EXTENSION) => name,
      _ => visual,
    };

    (!visual.is_empty()).then_some(visual)
  }
}
