use std::collections::BTreeSet;

use xrf_character::{CharacterProfile, Characters};
use xrf_engine_target::XrayEngine;

/// What a pick of a specific character sees (`CSE_ALifeTraderAbstract::specific_character`): the tree's characters in
/// their index order, the trader's profile with the rank and reputation drawn for it, the characters already given out,
/// and the engine whose rule it follows.
pub struct CharacterPick<'a> {
  pub characters: &'a Characters,
  pub profile: &'a CharacterProfile,
  /// The profile's rank, drawn once from its range; none where it states none (`NO_RANK`), which admits any.
  pub rank: Option<i32>,
  /// The profile's reputation, drawn once from its range; none where it states none, which admits any.
  pub reputation: Option<i32>,
  /// The characters picks have given out, which a pick by class passes over.
  pub used: &'a BTreeSet<String>,
  /// The engine the tree runs on, whose rule the pick follows where the engines differ.
  pub engine: XrayEngine,
}
