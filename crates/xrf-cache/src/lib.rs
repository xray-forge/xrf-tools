#![doc = include_str!("../README.md")]

pub(crate) mod app_cache;
pub(crate) mod app_cache_eviction;
pub(crate) mod app_cache_policy;
pub(crate) mod app_cache_store;
pub(crate) mod derived_data_cache;
pub(crate) mod derived_data_hierarchy;
pub(crate) mod derived_data_key;
pub(crate) mod packaged_derived_data;

#[cfg(test)]
mod tests;

pub use crate::app_cache::AppCache;
pub use crate::app_cache_eviction::AppCacheEviction;
pub use crate::app_cache_policy::{AppCachePolicy, DEFAULT_APP_CACHE_POLICY};
pub use crate::app_cache_store::AppCacheStore;
pub use crate::derived_data_cache::DerivedDataCache;
pub use crate::derived_data_key::DerivedDataKey;
