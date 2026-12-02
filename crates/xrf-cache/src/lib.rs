#![doc = include_str!("../README.md")]

pub(crate) mod app_cache;
pub(crate) mod app_cache_eviction;
pub(crate) mod app_cache_policy;
pub(crate) mod app_cache_store;
#[cfg(test)]
mod tests;

pub use crate::app_cache::AppCache;
pub use crate::app_cache_eviction::AppCacheEviction;
pub use crate::app_cache_policy::{AppCachePolicy, DEFAULT_APP_CACHE_POLICY};
pub use crate::app_cache_store::AppCacheStore;
