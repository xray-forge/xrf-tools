use std::sync::Arc;

use xrf_character::CharacterRange;
use xrf_engine_target::XrayEngine;
use xrf_game_hooks::{Hook, HookKind, HookListing};
use xrf_game_objects::ObjectTrader;
use xrf_random::RandomStream;

use crate::character::character_pick::CharacterPick;

/// Chooser of a trader's specific character, returning its id or `None`. Draws come from the trader's own stream.
pub type CharacterChooser = dyn Fn(&CharacterPick<'_>, &mut RandomStream) -> Option<String> + Send + Sync;

/// Hooks of NPC identity, which keep the engine's behaviour until a script replaces it.
#[derive(Clone, Debug)]
pub struct CharacterHooks {
  /// Chooses a trader's specific character (`CSE_ALifeTraderAbstract::specific_character`). The default is X-Ray's rule
  /// for the tree's engine ([`CharacterHooks::choose`]).
  pub choose_character: Hook<CharacterChooser>,
}

impl Default for CharacterHooks {
  fn default() -> Self {
    Self {
      choose_character: Hook::new(
        "simulation.choose_character",
        HookKind::Modifier,
        Arc::new(Self::choose),
      ),
    }
  }
}

impl CharacterHooks {
  /// Exclusive rank and reputation distance from a profile (`RANK_DELTA`, `REPUTATION_DELTA`).
  const DELTA: i32 = 10;

  /// Lists every hook with its kind and whether it has its default.
  pub fn list(&self) -> Vec<HookListing> {
    let Self { choose_character } = self;

    vec![choose_character.get_listing()]
  }

  /// Chooses a character as X-Ray does, skipping `no_random` characters.
  ///
  /// A pinned character wins, then a random unused one of the profile's class within ten points of rank and reputation,
  /// then a `team_default` fallback. Without a fallback the extended engine still draws from the matches first, while
  /// vanilla returns nothing. The extended engine compares only unset single values, so a profile with a rank or
  /// reputation matches only through the comparison's overflow, which is kept.
  pub fn choose(pick: &CharacterPick<'_>, random: &mut RandomStream) -> Option<String> {
    if let Some(id) = pick.profile.get_specific_character() {
      return Some(id.to_owned());
    }

    let mut matches: Vec<&str> = Vec::new();
    let mut fallbacks: Vec<&str> = Vec::new();

    for character in pick.characters.get_characters().values() {
      if !character.is_random()
        || pick
          .profile
          .get_class()
          .is_some_and(|class| character.get_class() != Some(class))
      {
        continue;
      }

      if character.is_team_default() {
        fallbacks.push(character.get_id());
      }

      let is_near: bool = Self::is_near(pick.rank, Self::compared_value(pick.engine, character.get_rank()))
        && Self::is_near(
          pick.reputation,
          Self::compared_value(pick.engine, character.get_reputation()),
        );

      if is_near && !pick.used.contains(character.get_id()) {
        matches.push(character.get_id());
      }
    }

    let candidates: &[&str] = match (pick.engine, matches.is_empty()) {
      (XrayEngine::Extended, _) if fallbacks.is_empty() => &matches,
      (_, true) => &fallbacks,
      (_, false) => &matches,
    };

    if candidates.is_empty() {
      return None;
    }

    let index: u64 = random.below(candidates.len() as u64);

    candidates
      .get(usize::try_from(index).unwrap_or_default())
      .map(|id| (*id).to_owned())
  }

  /// Returns the rank or reputation to compare: a single value on vanilla, and `NO_VALUE` for a range, a missing value
  /// or the extended engine.
  fn compared_value(engine: XrayEngine, range: Option<CharacterRange>) -> i32 {
    match (engine, range) {
      (XrayEngine::Vanilla, Some(range)) if range.is_single() => range.min,
      _ => ObjectTrader::NO_VALUE,
    }
  }

  /// Returns whether `character` is near `profile`, as `_abs(character - profile) < DELTA` with 32-bit wrapping. A
  /// profile without a value accepts every character.
  fn is_near(profile: Option<i32>, character: i32) -> bool {
    profile.is_none_or(|profile| character.wrapping_sub(profile).wrapping_abs() < Self::DELTA)
  }
}
