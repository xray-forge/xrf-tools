// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(2) @binding(0) var<storage, read> positions: array<f32>;
@group(2) @binding(1) var<storage, read> uvs: array<f32>;
@group(2) @binding(2) var<storage, read> indices: array<u32>;
@group(2) @binding(3) var<uniform> wind: GrassWind;
@group(2) @binding(4) var<storage, read_write> card_vertices: array<u32>;
@group(2) @binding(5) var<storage, read_write> card_triangles: array<u32>;
@group(2) @binding(6) var<storage, read_write> card_cells: array<u32>;
@group(2) @binding(7) var<storage, read_write> card_firsts: array<u32>;
@group(2) @binding(8) var<storage, read_write> card_tufts: array<u32>;
@group(2) @binding(9) var<storage, read_write> card_count: array<u32, 4>;
@group(2) @binding(10) var<storage, read_write> card_draw: array<u32, 4>;
