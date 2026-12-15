// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(0) @binding(0) var source_depth: texture_depth_2d;
@group(0) @binding(1) var source_level: texture_2d<f32>;
@group(0) @binding(3) var cover_level: texture_storage_2d<rg32float, write>;
@group(0) @binding(4) var cover_source: texture_2d<f32>;
@group(0) @binding(5) var tile_level_0: texture_storage_2d<r32float, write>;
@group(0) @binding(6) var tile_level_1: texture_storage_2d<r32float, write>;
@group(0) @binding(7) var tile_level_2: texture_storage_2d<r32float, write>;
@group(0) @binding(8) var tile_level_3: texture_storage_2d<r32float, write>;
@group(0) @binding(9) var tile_level_4: texture_storage_2d<r32float, write>;
@group(0) @binding(10) var tile_level_5: texture_storage_2d<r32float, write>;
@group(0) @binding(11) var tile_level_6: texture_storage_2d<r32float, write>;
