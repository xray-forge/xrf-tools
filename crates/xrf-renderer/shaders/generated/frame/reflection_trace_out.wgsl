// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(4) @binding(0) var traced_out: texture_storage_2d<rgba16float, write>;
@group(4) @binding(1) var ends_out: texture_storage_2d<r32float, write>;
@group(4) @binding(2) var<storage, read_write> denoiser_tiles_out: array<u32>;
@group(4) @binding(3) var<storage, read_write> denoiser_tile_args: array<atomic<u32>>;
