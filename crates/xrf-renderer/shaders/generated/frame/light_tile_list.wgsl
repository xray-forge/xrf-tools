// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(1) @binding(0) var depth_target: texture_depth_2d;
@group(1) @binding(1) var<storage, read> counts: array<u32>;
@group(1) @binding(2) var<uniform> lights: Lights;
@group(1) @binding(3) var<storage, read_write> light_tiles_out: array<u32>;
@group(1) @binding(4) var<storage, read_write> light_tile_args_out: array<atomic<u32>>;
