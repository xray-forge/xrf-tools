/// The application cache client the renderer's derived data is kept in, by every host: the `AppCacheStore` of this name
/// is the `DerivedDataCache` a host hands the renderer (`RenderQueue::with_derived_data_cache`).
pub const RENDERER_CACHE_CLIENT: &str = "renderer";
