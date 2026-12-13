use xrf_game_config::ConfigReader;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRegistry, ObjectTrader, ObjectVisual};
use xrf_spawn::AlifeClass;

use crate::character::simulation_characters::SimulationCharacters;

/// What a section makes a creature with as it is created, whoever creates it (a new game's squads, a spawn command,
/// later a respawn): the visual it wears until a specific character dresses it (`CSE_ALifeDynamicObjectVisual`'s
/// constructor) and, for a stalker or trader, the profile its character is picked from (`CSE_ALifeTraderAbstract`'s).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulationCreature {
  pub visual: Option<ObjectVisual>,
  pub profile: String,
}

impl SimulationCreature {
  /// Trader profile key; a section without one picks from `default`.
  const PROFILE_KEY: &'static str = "character_profile";
  const DEFAULT_PROFILE: &'static str = "default";
  /// Visual key of an object's section.
  const VISUAL_KEY: &'static str = "visual";

  /// Health every creature is created at.
  const CREATED_HEALTH: f32 = 1.0;

  /// Reads what `section` makes a creature with.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      visual: section
        .read::<String>(Self::VISUAL_KEY)
        .and_then(|visual| ObjectVisual::of_name(&visual)),
      profile: section
        .read::<String>(Self::PROFILE_KEY)
        .unwrap_or_else(|| String::from(Self::DEFAULT_PROFILE)),
    }
  }

  /// Makes created object `id` a creature of this section: at full health, in its visual, and for a stalker or trader a
  /// trader of its profile with a specific character picked by `characters`, as X-Ray's `STATE_Read` picks one on the
  /// new object; a stalker's trader row reloads from nothing (`ObjectTrader::is_made_infinite_ammo`). The error names
  /// why no character was picked; the creature is made all the same.
  pub fn make(
    &self,
    objects: &mut ObjectRegistry,
    id: ObjectId,
    characters: &SimulationCharacters<'_>,
  ) -> Result<(), String> {
    objects.set_creature(
      id,
      ObjectCreature {
        health: Self::CREATED_HEALTH,
      },
    );

    if let Some(visual) = &self.visual {
      objects.set_visual(id, visual.clone());
    }

    let Some(class) = objects
      .get_records()
      .get(id)
      .map(|record| AlifeClass::from_cls_id(&record.class))
      .filter(ObjectTrader::is_of_class)
    else {
      return Ok(());
    };

    objects.set_trader(
      id,
      ObjectTrader {
        profile: self.profile.clone(),
        character: None,
        rank: None,
        reputation: None,
        is_infinite_ammo: ObjectTrader::is_made_infinite_ammo(&class),
      },
    );

    characters.pick(objects, id)
  }
}
