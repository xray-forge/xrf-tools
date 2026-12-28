use xray_spawn::AlifeClass;
use xrf_game_config::ConfigReader;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRegistry, ObjectTrader, ObjectVisual};

use crate::character::simulation_characters::SimulationCharacters;

/// Settings of a section for a creature created from it, by a new game's squad or a spawn command.
///
/// They are the visual it has until a specific character sets another (`CSE_ALifeDynamicObjectVisual`) and, for a
/// stalker or trader, the profile its character is chosen from (`CSE_ALifeTraderAbstract`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulationCreature {
  pub visual: Option<ObjectVisual>,
  pub profile: String,
}

impl SimulationCreature {
  /// Key of a trader's profile; a section without it uses `default`.
  const PROFILE_KEY: &'static str = "character_profile";
  const DEFAULT_PROFILE: &'static str = "default";
  /// Key of an object's visual.
  const VISUAL_KEY: &'static str = "visual";

  /// Health of a created creature.
  const CREATED_HEALTH: f32 = 1.0;

  /// Reads the settings of `section`.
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

  /// Makes the created object `id` a creature of this section, with full health and the section's visual.
  ///
  /// A stalker or trader also becomes a trader of its profile with a specific character chosen by `characters`, as
  /// X-Ray's `STATE_Read` does for a new object. A stalker's trader row reloads without using ammo
  /// (`ObjectTrader::is_made_infinite_ammo`). The error says why no character was chosen; the creature is created
  /// anyway.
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
