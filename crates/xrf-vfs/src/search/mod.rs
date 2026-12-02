//! How a VFS snapshot is read: the ordered search, its search paths and their scopes, the plan a search is mounted
//! from, and what lookups and listings answer.

mod listing;
mod path;
#[cfg(test)]
mod tests;
mod xray_read_handle;
mod xray_resolution;
mod xray_search;
mod xray_search_plan;

pub use listing::{XrayDirectoryListing, XrayMountedEntry, XraySearchedSource, XrayShadowedCopy, XrayShadowingEntry};
pub(crate) use path::XrayMountSelection;
pub use path::{XrayLookupScope, XraySearchKey, XraySearchPath};
pub use xray_read_handle::XrayReadHandle;
pub use xray_resolution::XrayResolution;
pub use xray_search::XraySearch;
pub use xray_search_plan::XraySearchPlan;
