// Generated from Rust declarations; do not edit. Regenerate with `cargo test`.

#import "generated/structs"

@group(3) @binding(0) var<uniform> lighting: Lighting;
@group(3) @binding(1) var<storage, read> exposure: Exposure;
@group(3) @binding(2) var material_lut: texture_3d<f32>;
@group(3) @binding(3) var lut_sampler: sampler;
@group(3) @binding(4) var shadow_maps: texture_depth_2d_array;
@group(3) @binding(5) var far_shadow_maps: texture_depth_2d_array;
@group(3) @binding(6) var frame_shadow_maps: texture_depth_2d_array;
@group(3) @binding(7) var<uniform> shadows: Shadows;
@group(3) @binding(8) var<uniform> glass: Glass;
@group(3) @binding(9) var glass_scene: texture_2d<f32>;
@group(3) @binding(10) var scene_sampler: sampler;
@group(3) @binding(11) var depth_target: texture_depth_2d;
@group(3) @binding(12) var shadow_compare: sampler_comparison;
