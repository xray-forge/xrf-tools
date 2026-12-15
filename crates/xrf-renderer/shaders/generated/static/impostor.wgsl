// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(2) @binding(0) var<storage, read> impostors: array<Impostor>;
@group(2) @binding(1) var<storage, read> corners: array<vec4<f32>>;
@group(2) @binding(2) var<storage, read> terms: array<vec4<u32>>;
@group(2) @binding(3) var<storage, read> impostor_list: array<u32>;
@group(2) @binding(4) var<storage, read> surfaces: array<Surface>;
