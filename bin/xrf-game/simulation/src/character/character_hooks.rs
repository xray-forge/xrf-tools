use std::sync::Arc;

use xrf_character::CharacterRange;
use xrf_engine_target::XrayEngine;
use xrf_error::XrfResult;
use xrf_game_hooks::{HookKind, HookPoint, HookRegistry};
use xrf_game_objects::ObjectTrader;
use xrf_random::RandomStream;

use crate::character::character_pick::CharacterPick;

/// The pick of a trader's specific character: the character's id, none where the profile picks none. Its draws come
/// from the stream it is handed, which is the trader's own.
pub type CharacterChooser = dyn Fn(&CharacterPick<'_>, &mut RandomStream) -> Option<String> + Send + Sync;

/// The simulation's hook points about who an NPC is, each registered with the engine's own behaviour.
pub struct CharacterHooks;

impl CharacterHooks {
  /// Which specific character a trader is (`CSE_ALifeTraderAbstract::specific_character`): by default, X-Ray's rule
  /// for the tree's engine ([`CharacterHooks::choose`]).
  pub const CHOOSE: HookPoint<CharacterChooser> = HookPoint::new("simulation.choose_character", HookKind::Modifier);

  /// How far a character's rank and reputation may lie from a profile's, exclusive (`RANK_DELTA`, `REPUTATION_DELTA`).
  const DELTA: i32 = 10;

  /// Registers the points with their defaults.
  ///
  /// # Errors
  ///
  /// Returns an invalid error where a point is registered already.
  pub fn register(hooks: &mut HookRegistry) -> XrfResult<()> {
    hooks.register(&Self::CHOOSE, Arc::new(Self::choose) as Arc<CharacterChooser>)
  }

  /// X-Ray's pick. A profile pinning a character is that character. Otherwise every character in index order that is
  /// not `no_random` and is of the profile's class (any, for a profile naming none) is a candidate: a `team_default`
  /// one is a fallback, and one whose rank and reputation lie within ten of the profile's and that no pick gave out
  /// yet is a match. One match is drawn at random, else one fallback. The extended engine draws from the matches where
  /// a class has no fallback; vanilla picks nothing there (its `VERIFY` aside, it indexes an empty list).
  ///
  /// The extended engine reads a character's rank and reputation only as ranges and never sets the single value the
  /// comparison reads, so against a profile stating a rank or reputation no character matches but by the overflow of
  /// that comparison, which this keeps.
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

  /// The value of a character's rank or reputation the comparison reads: vanilla's one value, `NO_VALUE` for a range
  /// or none; the extended engine's always `NO_VALUE`.
  fn compared_value(engine: XrayEngine, range: Option<CharacterRange>) -> i32 {
    match (engine, range) {
      (XrayEngine::Vanilla, Some(range)) if range.is_single() => range.min,
      _ => ObjectTrader::NO_VALUE,
    }
  }

  /// Whether a character's value lies near a profile's, as `_abs(character - profile) < DELTA` works out in 32-bit
  /// arithmetic, overflow wrapping as the engine's build does. A profile stating none admits every character.
  fn is_near(profile: Option<i32>, character: i32) -> bool {
    profile.is_none_or(|profile| character.wrapping_sub(profile).wrapping_abs() < Self::DELTA)
  }
}
