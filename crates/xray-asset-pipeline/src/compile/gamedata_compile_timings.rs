use serde::Serialize;
use xrf_collections::BTreeMap;

use crate::compile::asset_rule_timing::AssetRuleTiming;
use crate::compile::level_part_timing::LevelPartTiming;
use crate::rule::AssetRule;

/// Time a compile spent on the units of each rule and on each part of each level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamedataCompileTimings {
  /// Units of each rule except the levels, which are timed by part.
  pub rules: BTreeMap<AssetRule, AssetRuleTiming>,
  /// Settled parts of the levels, in the order they started.
  pub level_parts: Vec<LevelPartTiming>,
}
