use std::sync::Arc;

use xrf_character::{CharacterProfile, CharacterRange, Characters, SpecificCharacter};
use xrf_engine_target::XrayEngine;
use xrf_game_hooks::HookRegistry;
use xrf_game_objects::{ObjectCharacter, ObjectId, ObjectRegistry, ObjectVisual};
use xrf_random::{RandomAddress, RandomStream};

use crate::character::character_hooks::{CharacterChooser, CharacterHooks};
use crate::character::character_pick::CharacterPick;

/// Assigns each new trader a specific character through the hook registry's chooser, as `STATE_Read` calls
/// `specific_character`, with rank and reputation from `set_specific_character`. Picks are stored in the registry, so
/// each happens once. Draws come from the game seed at a named domain and the trader's id (profile ranges at the
/// profile index), so picks are stable per seed; id-order picks see earlier picks' used characters, as X-Ray's creation
/// order does.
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

  /// Picks a character for every trader without one, in id order, as a new game registers spawn objects, and dresses
  /// traders whose spawn names one in that character's visual; returns an issue for each that picks none.
  pub fn pick_all(&self, objects: &mut ObjectRegistry) -> Vec<String> {
    let ids: Vec<ObjectId> = objects.get_traders().iter().map(|(id, _)| id).collect();

    ids.into_iter().filter_map(|id| self.pick(objects, id).err()).collect()
  }

  /// Picks trader `id`'s character when it has none; a spawn-named character is kept and not counted, as in X-Ray, and
  /// sets the trader's visual as `set_specific_character` does.
  /// Errors name why none was picked: an undeclared profile, an empty pick, or an undeclared character.
  pub fn pick(&self, objects: &mut ObjectRegistry, id: ObjectId) -> Result<(), String> {
    let Some(trader) = objects.get_traders().get(id) else {
      return Ok(());
    };

    if let Some(named) = &trader.character {
      let visual: Option<ObjectVisual> = self
        .characters
        .find_character(named)
        .and_then(SpecificCharacter::get_visual)
        .and_then(ObjectVisual::of_name);

      if let Some(visual) = visual {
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
      visual: character.get_visual().and_then(ObjectVisual::of_name),
    };

    objects.assign_character(id, assigned);

    Ok(())
  }

  /// Draws a value in `range` as `CRandom::randI(min, max)` does, `max` exclusive; a single value is returned as is.
  fn draw(&self, range: CharacterRange, domain: u64, entity: u64) -> i32 {
    if range.is_single() {
      return range.max;
    }

    let mut random: RandomStream = RandomStream::new(self.seed, Self::address(domain, entity));
    let span: u64 = u64::from(range.max.abs_diff(range.min));

    let step: i64 = i64::try_from(random.below(span)).unwrap_or_default();

    i32::try_from(i64::from(range.min) + step).unwrap_or(range.min)
  }

  /// Returns the draw address for `entity` in `domain` at a new game's first step.
  fn address(domain: u64, entity: u64) -> RandomAddress {
    RandomAddress {
      domain,
      entity,
      step: 0,
      ordinal: 0,
    }
  }
}
