// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(0) @binding(0) var cover: texture_depth_2d;
@group(0) @binding(1) var cover_pyramid: texture_2d<f32>;
@group(0) @binding(2) var surface_lowest: texture_2d<f32>;
@group(0) @binding(3) var<uniform> wet: Wet;
@group(0) @binding(4) var slanted_rain: texture_storage_2d<rgba16float, write>;
