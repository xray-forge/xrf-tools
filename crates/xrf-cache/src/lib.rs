#![doc = include_str!("../README.md")]

pub(crate) mod app_cache;
pub(crate) mod app_cache_eviction;
pub(crate) mod app_cache_policy;
pub(crate) mod app_cache_store;
pub(crate) mod derived_data;
pub(crate) mod derived_data_cache;
pub(crate) mod derived_data_key;
pub(crate) mod stats;

#[cfg(test)]
mod tests;

pub use crate::app_cache::AppCache;
pub use crate::app_cache_eviction::AppCacheEviction;
pub use crate::app_cache_policy::{AppCachePolicy, DEFAULT_APP_CACHE_POLICY};
pub use crate::app_cache_store::AppCacheStore;
pub use crate::derived_data::DerivedData;
pub use crate::derived_data_cache::DerivedDataCache;
pub use crate::derived_data_key::DerivedDataKey;
pub use crate::stats::app_cache_stats::AppCacheStats;
pub use crate::stats::app_cache_store_usage::AppCacheStoreUsage;
pub use crate::stats::app_cache_usage::AppCacheUsage;
