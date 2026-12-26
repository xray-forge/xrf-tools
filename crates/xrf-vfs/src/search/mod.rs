//! Reading a VFS snapshot: the ordered search, its search paths and their scopes, the plan that mounts them, and the
//! results of lookups and listings.

mod listing;
mod path;
mod plan;
#[cfg(test)]
mod tests;
mod xray_resolution;
mod xray_search;
mod xray_search_recording;

pub use listing::{XrayDirectoryListing, XrayMountedEntry, XraySearchedSource, XrayShadowedCopy, XrayShadowingEntry};
pub(crate) use path::XrayMountSelection;
pub use path::{XrayLookupScope, XraySearchKey, XraySearchPath};
pub use plan::XraySearchPlan;
pub use xray_resolution::XrayResolution;
pub use xray_search::XraySearch;
pub(crate) use xray_search_recording::XraySearchRecording;
