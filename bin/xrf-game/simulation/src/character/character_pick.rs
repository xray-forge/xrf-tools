use std::collections::BTreeSet;

use xrf_character::{CharacterProfile, Characters};
use xrf_engine_target::XrayEngine;

/// Specific character pick input (`CSE_ALifeTraderAbstract::specific_character`): characters in index order, the
/// trader's profile with drawn rank and reputation, used characters, and the engine whose rule applies.
pub struct CharacterPick<'a> {
  pub characters: &'a Characters,
  pub profile: &'a CharacterProfile,
  /// Profile rank drawn once from its range; `None` (`NO_RANK`) admits any.
  pub rank: Option<i32>,
  /// Profile reputation drawn once from its range; `None` admits any.
  pub reputation: Option<i32>,
  /// Characters already handed out, which class picks skip.
  pub used: &'a BTreeSet<String>,
  /// Tree engine, whose rule applies where engines differ.
  pub engine: XrayEngine,
}
