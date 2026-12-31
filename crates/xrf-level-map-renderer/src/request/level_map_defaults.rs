use xrf_renderer_contract::RENDER_MAP_MOST_SUPERSAMPLING;

/// Default longer side of a level map in pixels, the size of the shipped maps.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const LEVEL_MAP_DEFAULT_LONG_SIDE: u32 = 2048;

/// Default frames drawn at a tile before the one that is kept, which the temporal passes need to converge.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const LEVEL_MAP_DEFAULT_SETTLE_FRAMES: u32 = 16;

/// Supersampling factors of a level map, lowest first.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const LEVEL_MAP_SUPERSAMPLINGS: [u32; 3] = [1, 2, RENDER_MAP_MOST_SUPERSAMPLING];

/// Weather cycle a level map is drawn in, as `CDemoRecord` does. Not every game has it.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub const LEVEL_MAP_WEATHER_CYCLE: &str = "map";
