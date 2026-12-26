use xrf_character::{CharacterProfile, Characters};
use xrf_collections::BTreeSet;
use xrf_engine_target::XrayEngine;

/// Input of a specific character choice (`CSE_ALifeTraderAbstract::specific_character`), with the characters in index
/// order.
pub struct CharacterPick<'a> {
  pub characters: &'a Characters,
  pub profile: &'a CharacterProfile,
  /// Profile rank drawn once from its range; `None` (`NO_RANK`) accepts any.
  pub rank: Option<i32>,
  /// Profile reputation drawn once from its range; `None` accepts any.
  pub reputation: Option<i32>,
  /// Characters already assigned, which a choice by class skips.
  pub used: &'a BTreeSet<String>,
  /// Engine of the tree, whose rule applies where engines differ.
  pub engine: XrayEngine,
}
