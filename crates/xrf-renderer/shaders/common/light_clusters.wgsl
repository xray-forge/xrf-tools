#import "generated/structs"

// Records of the local lights and the view clusters they are binned into, as
// `feature/lighting/lights/records/light_record.rs` and `feature/lighting/lights/lights_uniform.rs` write them.

// Number of tiles across and down the view, of slices along it, and of clusters in all.
const LIGHT_CLUSTERS_X: u32 = 16u;
const LIGHT_CLUSTERS_Y: u32 = 9u;
const LIGHT_CLUSTERS_Z: u32 = 24u;
const LIGHT_CLUSTERS: u32 = 3456u;

// Most lights in one cluster; any more reaching it leave it unlit.
const LIGHT_CLUSTER_CAPACITY: u32 = 64u;

// Returns the view distance at which a slice starts, spaced exponentially from the near plane to the far one.
fn light_slice_depth(lights: Lights, slice: f32) -> f32 {
  return lights.near * pow(lights.far / lights.near, slice / f32(LIGHT_CLUSTERS_Z));
}

// Returns the column of clusters of a point of the frame, the top row first.
fn light_column(screen: vec2<f32>) -> vec2<u32> {
  let grid: vec2<f32> = vec2<f32>(f32(LIGHT_CLUSTERS_X), f32(LIGHT_CLUSTERS_Y));

  return vec2<u32>(clamp(floor(screen * grid), vec2<f32>(0.0), grid - 1.0));
}

// Returns the slice of the view at `depth` metres along it.
fn light_slice(lights: Lights, depth: f32) -> u32 {
  return u32(clamp(
    floor(log(depth / lights.near) / log(lights.far / lights.near) * f32(LIGHT_CLUSTERS_Z)),
    0.0,
    f32(LIGHT_CLUSTERS_Z - 1u)
  ));
}

fn light_cluster_index(column: vec2<u32>, slice: u32) -> u32 {
  return column.x + (column.y + slice * LIGHT_CLUSTERS_Y) * LIGHT_CLUSTERS_X;
}

// Returns the cluster of a point of the frame `depth` metres along the view.
fn light_cluster(lights: Lights, screen: vec2<f32>, depth: f32) -> u32 {
  return light_cluster_index(light_column(screen), light_slice(lights, depth));
}
