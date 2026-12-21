// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(0) @binding(0) var<storage, read> models: array<GrassModel>;
@group(0) @binding(1) var<storage, read_write> keys: array<u32>;
@group(0) @binding(2) var<storage, read_write> shapes: array<vec4<f32>>;
@group(0) @binding(3) var<storage, read_write> cached: array<vec4<f32>>;
@group(0) @binding(4) var<uniform> params: GrassParams;
@group(0) @binding(5) var puddles: texture_2d<f32>;
@group(0) @binding(6) var<uniform> puddle_window: GrassPuddles;
