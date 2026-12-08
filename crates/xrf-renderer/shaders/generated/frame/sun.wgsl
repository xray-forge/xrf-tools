// Generated from Rust declarations; do not edit. Regenerate with `cargo test`.

#import "generated/structs"

@group(1) @binding(0) var albedo_target: texture_2d<f32>;
@group(1) @binding(1) var normal_target: texture_2d<f32>;
@group(1) @binding(2) var material_target: texture_2d<f32>;
@group(1) @binding(3) var depth_target: texture_depth_2d;
@group(1) @binding(4) var material_lut: texture_3d<f32>;
@group(1) @binding(5) var brdf_table: texture_2d<f32>;
@group(1) @binding(6) var lut_sampler: sampler;
@group(1) @binding(7) var<uniform> lighting: Lighting;
@group(1) @binding(8) var shadow_maps: texture_depth_2d_array;
@group(1) @binding(9) var far_shadow_maps: texture_depth_2d_array;
@group(1) @binding(10) var frame_shadow_maps: texture_depth_2d_array;
@group(1) @binding(11) var<uniform> shadows: Shadows;
@group(1) @binding(12) var contact_shadows: texture_2d<f32>;
@group(1) @binding(13) var<uniform> contact: ContactShadows;
@group(1) @binding(14) var sun_traced: texture_2d<f32>;
@group(1) @binding(15) var wet_surface: texture_2d<f32>;
@group(1) @binding(16) var wet_reach: texture_2d<f32>;
@group(1) @binding(17) var shadow_compare: sampler_comparison;
