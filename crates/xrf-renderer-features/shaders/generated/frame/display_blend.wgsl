// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(1) @binding(0) var scene: texture_storage_2d<rgba16float, read_write>;
@group(1) @binding(1) var layer: texture_2d<f32>;
@group(1) @binding(2) var<uniform> lighting: Lighting;
@group(1) @binding(3) var<storage, read> exposure: Exposure;
