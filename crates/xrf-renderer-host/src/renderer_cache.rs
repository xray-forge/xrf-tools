/// Name of the application cache client that keeps the renderer's derived data, the same for every host.
///
/// A host passes the `AppCacheStore` of this name to the renderer as its `DerivedDataCache`
/// (`RenderQueue::with_derived_data_cache`).
pub const RENDERER_CACHE_CLIENT: &str = "renderer";
