use std::collections::BTreeMap;

use serde::Serialize;

use crate::compile::asset_rule_timing::AssetRuleTiming;
use crate::compile::level_part_timing::LevelPartTiming;
use crate::rule::AssetRule;

/// Where a compile's time went: the units of each rule, and each part of each level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataCompileTimings {
  /// The units of each rule but the levels', which settle as their parts.
  pub rules: BTreeMap<AssetRule, AssetRuleTiming>,
  /// Each part of each level settled, in the order they started.
  pub level_parts: Vec<LevelPartTiming>,
}
