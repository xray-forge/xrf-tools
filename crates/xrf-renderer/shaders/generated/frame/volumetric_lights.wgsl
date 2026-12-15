// Generated from Rust declarations; do not edit. Regenerate with `XRF_TEST_UPDATE_SNAPSHOTS=1 cargo test`.

#import "generated/structs"

@group(1) @binding(0) var<storage, read> volumetric_lights: array<VolumetricLight>;
@group(1) @binding(1) var<storage, read> records: array<LightRecord>;
@group(1) @binding(2) var shadow_atlas: texture_depth_2d;
@group(1) @binding(3) var shadow_sampler: sampler_comparison;
@group(1) @binding(4) var<uniform> volumes: VolumetricLights;
@group(1) @binding(5) var depth_target: texture_depth_2d;
@group(1) @binding(6) var<uniform> lighting: Lighting;
