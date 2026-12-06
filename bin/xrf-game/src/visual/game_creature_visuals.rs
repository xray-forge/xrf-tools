use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use xrf_character::Characters;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry};
use xrf_ltx::Ltx;
use xrf_math::glam::Vec3;
use xrf_spawn::AlifeClass;

use crate::visual::game_idle_poses::GameIdlePoses;
use crate::visual::game_object_visual::GameObjectVisual;
use crate::visual::game_object_visuals::GameObjectVisuals;
use crate::visual::game_squad_place::GameSquadPlace;

/// Visuals of creatures created during play, from their sections and specific characters rather than spawn packets.
/// Monsters use their section's `visual`, stalkers their character's (`set_specific_character`), and spawned traders
/// keep their packet's object visual with the character's visual; each is posed by its class's idle cycle
/// (`GameIdlePoses`). Squad members created at one point are drawn in a ring around it, for display only, while no
/// goal source moves them (`GamePose::is_navigating`).
pub(crate) struct GameCreatureVisuals;

impl GameCreatureVisuals {
  /// Section key naming a creature's model.
  const VISUAL_KEY: &'static str = "visual";

  /// Visual extension sections may include, absent from model names.
  const VISUAL_EXTENSION: &'static str = ".ogf";

  /// Spacing between squad ring neighbours in metres, wider than a bind-pose stalker (about 1.8 m) or a dog, so members
  /// never overlap.
  pub(crate) const RING_SPACING: f32 = 2.0;

  /// Lists object visuals for game-created creatures in `objects`, one `Arc` per visual, spread around their squad
  /// points: monsters by `sections`, stalkers by `characters`, skipping those without a visual. Then adds spawned
  /// traders whose character names a visual, using `spawned`; each rests in its class cycle from `poses`, and a
  /// creature stands movable.
  pub(crate) fn list(
    objects: &ObjectRegistry,
    sections: &Ltx,
    characters: &Characters,
    spawned: &GameObjectVisuals,
    poses: &GameIdlePoses,
  ) -> Vec<GameObjectVisual> {
    let places: HashMap<ObjectId, GameSquadPlace> = Self::find_squad_places(objects);
    let mut visuals: HashMap<&str, Arc<str>> = HashMap::new();
    let mut object_visuals: Vec<GameObjectVisual> = Vec::new();

    for (id, record) in objects.get_records().iter() {
      let character: Option<&str> = Self::find_character_visual(objects, characters, id);

      if record.spawn_id != ObjectRecord::NO_SPAWN_ID {
        if let (Some(visual), Some(object_visual)) = (character, spawned.get(id)) {
          object_visuals.push(GameObjectVisual {
            visual: Arc::clone(visuals.entry(visual).or_insert_with(|| Arc::from(visual))),
            ..object_visual.clone()
          });
        }

        continue;
      }

      let visual: Option<&str> = if Self::is_monster(record) {
        Self::find_visual(sections, &record.section)
      } else {
        character
      };

      if let Some(visual) = visual {
        object_visuals.push(GameObjectVisual {
          id,
          visual: Arc::clone(visuals.entry(visual).or_insert_with(|| Arc::from(visual))),
          pose: poses.get(&AlifeClass::from_cls_id(&record.class)),
          group: None,
          offset: places.get(&id).map_or(Vec3::ZERO, Self::get_ring_offset),
          mobility: GameObjectVisuals::get_mobility(objects, id),
          is_walked: false,
        });
      }
    }

    object_visuals
  }

  /// Returns the specific character visual of trader `id`, if it is a trader with a character naming one.
  fn find_character_visual<'a>(objects: &ObjectRegistry, characters: &'a Characters, id: ObjectId) -> Option<&'a str> {
    let character: &str = objects.get_traders().get(id)?.character.as_deref()?;

    Self::trim_visual(characters.find_character(character)?.get_visual()?)
  }

  /// Returns each squad member's place in its squad, commander first, from the groups table.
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

  /// Returns the engine-space offset of a member at `place` from its squad point: evenly on a ring with
  /// [`Self::RING_SPACING`] between neighbours, at the point's height; zero for a squad of one.
  // todo: drop the ring once online AI places a squad's members where they stand.
  pub(crate) fn get_ring_offset(place: &GameSquadPlace) -> Vec3 {
    if place.count < 2 {
      return Vec3::ZERO;
    }

    let radius: f32 = Self::RING_SPACING / (2.0 * (PI / place.count as f32).sin());
    let angle: f32 = TAU * place.index as f32 / place.count as f32;

    Vec3::new(radius * angle.cos(), 0.0, radius * angle.sin())
  }

  /// Returns whether `record` is a monster by its server class.
  fn is_monster(record: &ObjectRecord) -> bool {
    matches!(
      AlifeClass::from_cls_id(&record.class),
      AlifeClass::SeMonster | AlifeClass::ClearSkySeMonster
    )
  }

  /// Returns `section`'s model name without extension, as the model pool drops it.
  fn find_visual<'a>(sections: &'a Ltx, section: &str) -> Option<&'a str> {
    Self::trim_visual(sections.section(section)?.get(Self::VISUAL_KEY)?)
  }

  /// Trims `visual` and drops its extension; `None` when empty.
  fn trim_visual(visual: &str) -> Option<&str> {
    let visual: &str = visual.trim();
    let stem: usize = visual.len().saturating_sub(Self::VISUAL_EXTENSION.len());
    let visual: &str = match (visual.get(..stem), visual.get(stem..)) {
      (Some(name), Some(extension)) if extension.eq_ignore_ascii_case(Self::VISUAL_EXTENSION) => name,
      _ => visual,
    };

    (!visual.is_empty()).then_some(visual)
  }
}
