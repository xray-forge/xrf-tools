use std::sync::Arc;

use xrf_character::{CharacterProfile, CharacterRange, Characters, SpecificCharacter};
use xrf_engine_target::XrayEngine;
use xrf_game_hooks::HookRegistry;
use xrf_game_objects::{ObjectCharacter, ObjectId, ObjectRegistry};
use xrf_random::{RandomAddress, RandomStream};

use crate::character::character_hooks::{CharacterChooser, CharacterHooks};
use crate::character::character_pick::CharacterPick;

/// Who each trader is: the specific character picked for it when it is created, as X-Ray's `STATE_Read` calls
/// `CSE_ALifeTraderAbstract::specific_character` on a new object, through the hook registry's chooser, with the rank
/// and reputation `set_specific_character` gives it. What it picks is the registry's state, so a pick is made once.
///
/// Every draw comes from the game's seed at a named domain and the trader's id (a profile's own range at the profile's
/// index, as X-Ray draws it once when it loads the profile), so a pick is the same for the same seed whatever else
/// draws. A pick made in id order uses the characters earlier picks gave out, as X-Ray's made in creation order.
pub struct SimulationCharacters<'a> {
  pub characters: &'a Characters,
  pub hooks: &'a HookRegistry,
  pub engine: XrayEngine,
  pub seed: u64,
}

impl SimulationCharacters<'_> {
  const PICK_DOMAIN: u64 = RandomAddress::domain("simulation.character.pick");
  const RANK_DOMAIN: u64 = RandomAddress::domain("simulation.character.rank");
  const REPUTATION_DOMAIN: u64 = RandomAddress::domain("simulation.character.reputation");
  const PROFILE_RANK_DOMAIN: u64 = RandomAddress::domain("simulation.character.profile_rank");
  const PROFILE_REPUTATION_DOMAIN: u64 = RandomAddress::domain("simulation.character.profile_reputation");

  /// Picks a character for every trader that has none, in id order, as a new game registers its spawn's objects;
  /// answering an issue for each that picks none.
  pub fn pick_all(&self, objects: &mut ObjectRegistry) -> Vec<String> {
    let ids: Vec<ObjectId> = objects
      .get_traders()
      .iter()
      .filter(|(_, trader)| trader.character.is_none())
      .map(|(id, _)| id)
      .collect();

    ids.into_iter().filter_map(|id| self.pick(objects, id).err()).collect()
  }

  /// Picks the character of trader `id` where it has none; a trader whose spawn names one keeps it, uncounted, as
  /// X-Ray's does. The error says why none is picked: a profile no list declares, one that picks none, or a pick
  /// naming a character no file declares.
  pub fn pick(&self, objects: &mut ObjectRegistry, id: ObjectId) -> Result<(), String> {
    let Some(trader) = objects.get_traders().get(id) else {
      return Ok(());
    };

    if trader.character.is_some() {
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
    let chooser: Arc<CharacterChooser> = self
      .hooks
      .get(&CharacterHooks::CHOOSE)
      .map_err(|error| error.to_string())?;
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
    };

    objects.assign_character(id, assigned);

    Ok(())
  }

  /// A value from `range` as `CRandom::randI(min, max)` draws one, from `min` up to `max`, never `max`; a single value
  /// as it is.
  fn draw(&self, range: CharacterRange, domain: u64, entity: u64) -> i32 {
    if range.is_single() {
      return range.max;
    }

    let mut random: RandomStream = RandomStream::new(self.seed, Self::address(domain, entity));
    let span: u64 = u64::from(range.max.abs_diff(range.min));

    let step: i64 = i64::try_from(random.below(span)).unwrap_or_default();

    i32::try_from(i64::from(range.min) + step).unwrap_or(range.min)
  }

  /// The address of a draw about `entity` in `domain`, at a new game's first step.
  fn address(domain: u64, entity: u64) -> RandomAddress {
    RandomAddress {
      domain,
      entity,
      step: 0,
    }
  }
}
