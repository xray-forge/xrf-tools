use std::sync::Arc;

use xrf_character::CharacterRange;
use xrf_engine_target::XrayEngine;
use xrf_error::XrfResult;
use xrf_game_hooks::{HookKind, HookPoint, HookRegistry};
use xrf_game_objects::ObjectTrader;
use xrf_random::RandomStream;

use crate::character::character_pick::CharacterPick;

/// Specific character chooser for a trader, returning the character id or `None`; draws come from the trader's own
/// stream.
pub type CharacterChooser = dyn Fn(&CharacterPick<'_>, &mut RandomStream) -> Option<String> + Send + Sync;

/// Simulation hook points for NPC identity, registered with engine behaviour.
pub struct CharacterHooks;

impl CharacterHooks {
  /// Picks a trader's specific character (`CSE_ALifeTraderAbstract::specific_character`); defaults to X-Ray's rule for
  /// the tree's engine ([`CharacterHooks::choose`]).
  pub const CHOOSE: HookPoint<CharacterChooser> = HookPoint::new("simulation.choose_character", HookKind::Modifier);

  /// Exclusive rank and reputation distance from a profile (`RANK_DELTA`, `REPUTATION_DELTA`).
  const DELTA: i32 = 10;

  /// Registers the points with their defaults.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when a point is already registered.
  pub fn register(hooks: &mut HookRegistry) -> XrfResult<()> {
    hooks.register(&Self::CHOOSE, Arc::new(Self::choose) as Arc<CharacterChooser>)
  }

  /// Picks as X-Ray does: a pinned character, else a random unused character of the profile's class within ten rank and
  /// reputation, else a `team_default` fallback; `no_random` characters are skipped. Without a fallback the extended
  /// engine still draws from matches, while vanilla picks nothing. The extended engine compares only unset single
  /// values, so rank or reputation profiles match only through the comparison's overflow, which is kept.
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

  /// Returns the rank or reputation value compared: vanilla's single value, or `NO_VALUE` for ranges and absence;
  /// always `NO_VALUE` on the extended engine.
  fn compared_value(engine: XrayEngine, range: Option<CharacterRange>) -> i32 {
    match (engine, range) {
      (XrayEngine::Vanilla, Some(range)) if range.is_single() => range.min,
      _ => ObjectTrader::NO_VALUE,
    }
  }

  /// Returns whether a character's value is near a profile's, as `_abs(character - profile) < DELTA` with 32-bit
  /// wrapping. Profiles without a value admit every character.
  fn is_near(profile: Option<i32>, character: i32) -> bool {
    profile.is_none_or(|profile| character.wrapping_sub(profile).wrapping_abs() < Self::DELTA)
  }
}
