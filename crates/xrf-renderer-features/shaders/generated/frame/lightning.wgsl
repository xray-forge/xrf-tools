// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(1) @binding(0) var<uniform> strike: LightningStrike;
@group(1) @binding(1) var strike_texture: texture_2d<f32>;
@group(1) @binding(2) var strike_sampler: sampler;
@group(1) @binding(3) var<storage, read> model_vertices: array<vec4<f32>>;
@group(1) @binding(4) var<storage, read> model_indices: array<u32>;
@group(1) @binding(5) var<uniform> lighting: Lighting;
