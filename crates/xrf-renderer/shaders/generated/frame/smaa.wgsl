// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(0) @binding(0) var source: texture_2d<f32>;
@group(0) @binding(1) var edges_texture: texture_2d<f32>;
@group(0) @binding(2) var weights_texture: texture_2d<f32>;
@group(0) @binding(3) var area_texture: texture_2d<f32>;
@group(0) @binding(4) var search_texture: texture_2d<f32>;
@group(0) @binding(5) var<uniform> antialiasing: Antialiasing;
@group(0) @binding(6) var linear_sampler: sampler;
@group(0) @binding(7) var point_sampler: sampler;
