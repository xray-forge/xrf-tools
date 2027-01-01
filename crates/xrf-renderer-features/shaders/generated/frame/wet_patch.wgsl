// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(1) @binding(0) var depth_target: texture_depth_2d;
@group(1) @binding(1) var albedo_target: texture_2d<f32>;
@group(1) @binding(2) var normal_target: texture_2d<f32>;
@group(1) @binding(3) var material_target: texture_2d<f32>;
@group(1) @binding(4) var relief_target: texture_2d<f32>;
@group(1) @binding(5) var cover: texture_depth_2d;
@group(1) @binding(6) var cover_pyramid: texture_2d<f32>;
@group(1) @binding(7) var slanted_rain: texture_2d<f32>;
@group(1) @binding(8) var surface_lowest: texture_2d<f32>;
@group(1) @binding(9) var puddles: texture_2d<f32>;
@group(1) @binding(10) var surface_water: texture_depth_2d;
@group(1) @binding(11) var splash: texture_2d_array<f32>;
@group(1) @binding(12) var flow: texture_2d<f32>;
@group(1) @binding(13) var ripples: texture_2d<f32>;
@group(1) @binding(14) var puddle_noise: texture_2d<f32>;
@group(1) @binding(15) var puddle_normal: texture_2d<f32>;
@group(1) @binding(16) var rain_rings: texture_2d<f32>;
@group(1) @binding(17) var wet_sampler: sampler;
@group(1) @binding(18) var<uniform> wet: Wet;
