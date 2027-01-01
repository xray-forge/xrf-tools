use xrf_character::{CharacterProfile, CharacterRange, Characters, SpecificCharacter};
use xrf_engine_target::XrayEngine;
use xrf_game_contract::CreatureTypes;
use xrf_game_objects::{ObjectCharacter, ObjectId, ObjectRegistry, ObjectVisual};
use xrf_random::{RandomAddress, RandomStream};

use crate::character::character_hooks::{CharacterChooser, CharacterHooks};
use crate::character::character_pick::CharacterPick;

/// Assigns each new trader a specific character through the hook, as `STATE_Read` calls `specific_character`, with the
/// rank and reputation of `set_specific_character`.
///
/// The registry stores each choice, so it is made once. Draws are keyed by the game seed, a named domain and the
/// trader's id, or the profile index for profile ranges, so they are stable for a seed. In id order each choice sees
/// the characters used before it.
pub struct SimulationCharacters<'a> {
  pub characters: &'a Characters,
  pub hooks: &'a CharacterHooks,
  /// Type of each creature by entity, which decides who has a character.
  pub creature_types: &'a CreatureTypes,
  pub engine: XrayEngine,
  pub seed: u64,
}

impl SimulationCharacters<'_> {
  const PICK_DOMAIN: u64 = RandomAddress::domain("simulation.character.pick");
  const RANK_DOMAIN: u64 = RandomAddress::domain("simulation.character.rank");
  const REPUTATION_DOMAIN: u64 = RandomAddress::domain("simulation.character.reputation");
  const PROFILE_RANK_DOMAIN: u64 = RandomAddress::domain("simulation.character.profile_rank");
  const PROFILE_REPUTATION_DOMAIN: u64 = RandomAddress::domain("simulation.character.profile_reputation");

  /// Assigns a character to every trader without one, in id order, and returns an issue for each left without a
  /// declared one.
  ///
  /// A trader whose spawn names a character gets that character's visual.
  pub fn pick_all(&self, objects: &mut ObjectRegistry) -> Vec<String> {
    let ids: Vec<ObjectId> = objects.get_traders().iter().map(|(id, _)| id).collect();

    ids.into_iter().filter_map(|id| self.pick(objects, id).err()).collect()
  }

  /// Assigns a character to trader `id` when it has none.
  ///
  /// A character named by the spawn is kept and not counted as used, as in X-Ray, and sets the trader's visual as
  /// `set_specific_character` does. The error says why the trader has no declared character: an undeclared
  /// profile, no choice, or an undeclared character, picked or named.
  pub fn pick(&self, objects: &mut ObjectRegistry, id: ObjectId) -> Result<(), String> {
    let Some(trader) = objects.get_traders().get(id) else {
      return Ok(());
    };

    if let Some(named) = &trader.character {
      let character: &SpecificCharacter = self
        .characters
        .find_character(named)
        .ok_or_else(|| format!("Trader {id} names character '{named}', which no character file declares"))?;

      if let Some(visual) = character.get_visual().and_then(ObjectVisual::of_name) {
        objects.set_visual(id, visual);
      }

      return Ok(());
    }

    let profile: &CharacterProfile = self.characters.find_profile(&trader.profile).ok_or_else(|| {
      format!(
        "Trader {id} names profile '{}', which no profile list declares",
        trader.profile
      )
    })?;
    let profile_index: u64 = self
      .characters
      .get_profiles()
      .get_index_of(profile.get_id())
      .unwrap_or_default() as u64;
    let chooser: &CharacterChooser = self.hooks.choose_character.get();
    let pick: CharacterPick<'_> = CharacterPick {
      characters: self.characters,
      profile,
      rank: profile
        .get_rank()
        .map(|range| self.draw(range, Self::PROFILE_RANK_DOMAIN, profile_index)),
      reputation: profile
        .get_reputation()
        .map(|range| self.draw(range, Self::PROFILE_REPUTATION_DOMAIN, profile_index)),
      used: objects.get_used_characters(),
      engine: self.engine,
    };
    let mut random: RandomStream = RandomStream::new(self.seed, Self::address(Self::PICK_DOMAIN, id.get_raw()));
    let chosen: String = chooser(&pick, &mut random).ok_or_else(|| {
      format!(
        "Trader {id}'s profile '{}' picks no specific character",
        profile.get_id()
      )
    })?;
    let character: &SpecificCharacter = self
      .characters
      .find_character(&chosen)
      .ok_or_else(|| format!("Trader {id} is picked as '{chosen}', which no character file declares"))?;
    let entity: u64 = id.get_raw();
    let assigned: ObjectCharacter = ObjectCharacter {
      id: chosen,
      rank: trader.rank.or_else(|| {
        character
          .get_rank()
          .map(|range| self.draw(range, Self::RANK_DOMAIN, entity))
      }),
      reputation: trader.reputation.or_else(|| {
        character
          .get_reputation()
          .map(|range| self.draw(range, Self::REPUTATION_DOMAIN, entity))
      }),
      visual: character.get_visual().and_then(ObjectVisual::of_name),
    };

    objects.assign_character(id, assigned);

    Ok(())
  }

  /// Draws a value in `range` as `CRandom::randI(min, max)` does, with `max` exclusive. A single value is returned as
  /// is.
  fn draw(&self, range: CharacterRange, domain: u64, entity: u64) -> i32 {
    if range.is_single() {
      return range.max;
    }

    let mut random: RandomStream = RandomStream::new(self.seed, Self::address(domain, entity));
    let span: u64 = u64::from(range.max.abs_diff(range.min));

    let step: i64 = i64::try_from(random.below(span)).unwrap_or_default();

    i32::try_from(i64::from(range.min) + step).unwrap_or(range.min)
  }

  /// Returns the draw address of `entity` in `domain` at the first step of a new game.
  fn address(domain: u64, entity: u64) -> RandomAddress {
    RandomAddress {
      domain,
      entity,
      step: 0,
      ordinal: 0,
    }
  }
}
