use xrf_game_config::ConfigReader;
use xrf_game_contract::CreatureType;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRegistry, ObjectTrader, ObjectVisual};

use crate::character::simulation_characters::SimulationCharacters;

/// Settings of a section for a creature created from it, by a new game's squad or a spawn command.
///
/// They are the visual it has until a specific character sets another (`CSE_ALifeDynamicObjectVisual`) and, for a
/// stalker, the profile its character is chosen from (`CSE_ALifeTraderAbstract`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulationCreature {
  pub visual: Option<ObjectVisual>,
  pub profile: String,
}

impl SimulationCreature {
  /// Key of a trader's profile.
  pub const PROFILE_KEY: &'static str = "character_profile";
  /// Profile of a section that names none.
  pub const DEFAULT_PROFILE: &'static str = "default";
  /// Key of an object's visual.
  const VISUAL_KEY: &'static str = "visual";

  /// Health of a created creature.
  pub const CREATED_HEALTH: f32 = 1.0;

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
  /// A stalker also gets a trader row of its profile with a specific character chosen by `characters`, as
  /// X-Ray's `STATE_Read` does for a new object. Only a stalker's weapons reload without using ammo, as the constructor
  /// of `CSE_ALifeHumanStalker` sets. The error says why no character was chosen; the creature is created anyway.
  pub fn make(
    &self,
    objects: &mut ObjectRegistry,
    id: ObjectId,
    characters: &SimulationCharacters<'_>,
  ) -> Result<(), String> {
    self.set_rows(objects, id, characters.creature_types.find(objects, id));

    characters.pick(objects, id)
  }

  /// Gives object `id` the rows that [`Self::make`] does for a creature of `type`, with no character picked yet.
  pub fn set_rows(&self, objects: &mut ObjectRegistry, id: ObjectId, r#type: Option<CreatureType>) {
    objects.set_creature(
      id,
      ObjectCreature {
        health: Self::CREATED_HEALTH,
      },
    );

    if let Some(visual) = &self.visual {
      objects.set_visual(id, visual.clone());
    }

    if let Some(r#type @ (CreatureType::Actor | CreatureType::Stalker)) = r#type {
      objects.set_trader(
        id,
        ObjectTrader {
          profile: self.profile.clone(),
          character: None,
          rank: None,
          reputation: None,
          is_infinite_ammo: r#type == CreatureType::Stalker,
        },
      );
    }
  }
}
