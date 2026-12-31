//! Comparison of two gamedata trees.

mod engine_comparer;
mod gamedata_compare_options;
mod gamedata_comparer;
mod gamedata_comparison;
mod gamedata_difference;
mod gamedata_match;
mod level_breakable_comparer;
mod level_breakable_comparison;
mod level_light_comparer;
mod level_light_comparison;
mod level_map_comparer;
mod light_spread;

pub use gamedata_compare_options::GamedataCompareOptions;
pub use gamedata_comparer::GamedataComparer;
pub use gamedata_comparison::GamedataComparison;
pub use gamedata_difference::GamedataDifference;
#[cfg(test)]
pub(crate) use light_spread::LightSpread;
