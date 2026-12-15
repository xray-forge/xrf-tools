// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(4) @binding(0) var<uniform> lighting: Lighting;
@group(4) @binding(1) var<uniform> water: Water;
@group(4) @binding(2) var<uniform> refractive: RefractiveWater;
@group(4) @binding(3) var depth_target: texture_depth_2d;
@group(4) @binding(4) var sky_cube_0: texture_cube<f32>;
@group(4) @binding(5) var sky_cube_1: texture_cube<f32>;
@group(4) @binding(6) var sky_clamp: sampler;
@group(4) @binding(7) var nearest_water: texture_depth_2d;
@group(4) @binding(8) var water_scene: texture_2d<f32>;
@group(4) @binding(9) var reflection_history: texture_2d<f32>;
@group(4) @binding(10) var nearest_depth: texture_2d<f32>;
@group(4) @binding(11) var material_target: texture_2d<f32>;
@group(4) @binding(12) var water_current: texture_2d<f32>;
@group(4) @binding(13) var<storage, read_write> water_rays: array<u32>;
@group(4) @binding(14) var<storage, read_write> water_seen: u32;
