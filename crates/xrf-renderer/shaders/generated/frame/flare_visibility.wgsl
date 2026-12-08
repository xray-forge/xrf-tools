// Generated from Rust declarations; do not edit. Regenerate with `cargo test`.

#import "generated/structs"

@group(1) @binding(0) var<uniform> flares: Flares;
@group(1) @binding(1) var<storage, read_write> state: array<f32, 4>;
@group(1) @binding(2) var depth_target: texture_depth_2d;
@group(1) @binding(3) var shadow_maps: texture_depth_2d_array;
@group(1) @binding(4) var far_shadow_maps: texture_depth_2d_array;
@group(1) @binding(5) var frame_shadow_maps: texture_depth_2d_array;
@group(1) @binding(6) var<uniform> shadows: Shadows;
@group(1) @binding(7) var shadow_compare: sampler_comparison;
