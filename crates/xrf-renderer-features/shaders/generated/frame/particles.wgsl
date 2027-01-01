// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(1) @binding(0) var<storage, read> vertices: array<ParticleVertex>;
@group(1) @binding(1) var<storage, read> surfaces: array<ParticleSurface>;
@group(1) @binding(2) var<uniform> lighting: Lighting;
@group(1) @binding(3) var<storage, read> exposure: Exposure;
@group(1) @binding(4) var sun_maps_cascades: texture_depth_2d_array;
@group(1) @binding(5) var<uniform> shadows: Shadows;
@group(1) @binding(6) var depth_target: texture_depth_2d;
@group(1) @binding(7) var clamped_sampler: sampler;
