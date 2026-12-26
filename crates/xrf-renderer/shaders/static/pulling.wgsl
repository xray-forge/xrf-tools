#import "static/sway"
#import "static/records"
#import "static/vertex"
#import "generated/static/draw"

// Vertex pulling of a batch's visible clusters: each cluster is one instance of `CLUSTER_VERTICES` vertices, read from
// its layout's arena through the shared index arena.

// Returns a tree's vertex swayed by the draw's wind (`static/sway`).
fn swayed(world: vec3<f32>, foot: f32, rigidity: f32, foliage: vec2<f32>) -> vec3<f32> {
  return tree_swayed(wind, world, foot, rigidity, foliage);
}

// Returns the same vertex swayed by the previous frame's wind.
fn swayed_before(world: vec3<f32>, foot: f32, rigidity: f32, foliage: vec2<f32>) -> vec3<f32> {
  return tree_swayed_before(wind, world, foot, rigidity, foliage);
}

struct PulledVertex {
  word: u32,
  place: Place,
  surface: u32,
  entry: vec2<u32>,
};

fn pull(vertex_index: u32, instance_index: u32) -> PulledVertex {
  let entry: vec2<u32> = lists[instance_index];
  let cluster: Cluster = clusters[entry.x];
  // A cluster short of 128 triangles collapses its tail onto its last corner.
  let corner: u32 = min(vertex_index, cluster.triangles * 3u - 1u);
  let vertex: u32 = cluster.vertex_start + indices[cluster.first_index + corner];

  return PulledVertex(vertex * VERTEX_WORDS, places[entry.y], slots[cluster.slot].surface, entry);
}

// The first words of the three corners of the triangle a pulled vertex belongs to.
fn pull_triangle(vertex_index: u32, instance_index: u32) -> vec3<u32> {
  let cluster: Cluster = clusters[lists[instance_index].x];
  let corner: u32 = min(vertex_index, cluster.triangles * 3u - 1u);
  let first: u32 = cluster.first_index + corner - corner % 3u;

  return (cluster.vertex_start + vec3<u32>(indices[first], indices[first + 1u], indices[first + 2u])) * VERTEX_WORDS;
}
