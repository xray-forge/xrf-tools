//! Searches declared before anything is mounted: their search paths in order, and the mounts each becomes.

mod planned_search_path;
mod xray_search_plan;

pub(crate) use planned_search_path::PlannedSearchPath;
pub use xray_search_plan::XraySearchPlan;
