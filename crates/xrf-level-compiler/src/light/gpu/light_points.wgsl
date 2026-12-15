// The light each of a batch's points gathers from the lights reaching it, as the CPU's `LightPoint::LEVEL` gathers it:
// each light's shadow ray traced through the ray model of `ray_scene.wgsl`, and what it lets through summed by role,
// each role's lights in their order.
//
// A workgroup lights a cluster, points lying close together, a lane a point. Its lanes take the cluster's lights in
// step, so at any moment they trace one light's rays, which run alike.

struct Light {
  // Where it lies, and how far squared it reaches, for a light at a position.
  position: vec3<f32>,
  range_squared: f32,
  // The direction toward a directional light.
  toward: vec3<f32>,
  energy: f32,
  diffuse: vec3<f32>,
  falloff: f32,
  // Constant, linear and quadratic.
  attenuation: vec3<f32>,
  is_directional: u32,
}

struct Point {
  position: vec3<f32>,
  // The skip code of the face its rays pass.
  skip: u32,
  normal: vec3<f32>,
  _pad: u32,
}

struct Cluster {
  first_point: u32,
  point_count: u32,
  // The first of its lights among `cluster_lights`: its static lights, then the sky's, then the suns.
  first_light: u32,
  rgb_count: u32,
  hemi_count: u32,
  sun_count: u32,
  _pad0: u32,
  _pad1: u32,
}

// A point's light (`LightColor`), five floats tightly packed.
struct Color {
  rgb: array<f32, 3>,
  hemi: f32,
  sun: f32,
}

@group(1) @binding(0) var<storage, read> lights: array<Light>;
@group(1) @binding(1) var<storage, read> points: array<Point>;
@group(1) @binding(2) var<storage, read> clusters: array<Cluster>;
// The clusters' lights, by their place among `lights`.
@group(1) @binding(3) var<storage, read> cluster_lights: array<u32>;
@group(1) @binding(4) var<storage, read_write> colors: array<Color>;

// `LightGpuCluster::MOST_POINTS`.
const CLUSTER_LANES: u32 = 256u;

// `LightPoint`'s constants of the same names, and the bits of its rays' rules.
override POINT_LIFT: f32;
override HEMI_LIFT: f32;
override DIRECTIONAL_RANGE: f32;
override RULES: u32;

const ROLE_RGB: u32 = 0u;
const ROLE_HEMI: u32 = 1u;
const ROLE_SUN: u32 = 2u;

// `Fvector::normalize_safe`'s least squared length, `f32::MIN_POSITIVE`.
const LEAST_SQUARED_LENGTH: f32 = 1.17549435e-38;

// What `light` of `role` gives `lit`, whose rays start at `lifted` (`LightPoint::get_ray`, `LightTerm::get_amount`);
// nothing, and no ray, where the light is behind the point or out of reach.
fn gather(light: Light, role: u32, lit: Point, lifted: vec3<f32>) -> f32 {
  if (light.is_directional != 0u) {
    let cosine: f32 = dot(light.toward, lit.normal);

    if (cosine <= 0.0) {
      return 0.0;
    }

    let origin: vec3<f32> = select(lifted, lifted + light.toward * HEMI_LIFT, role == ROLE_HEMI);
    let factor: f32 = select(light.energy, cosine * light.energy, role == ROLE_RGB);

    return factor * trace(origin, light.toward, DIRECTIONAL_RANGE, lit.skip, RULES);
  }

  let offset: vec3<f32> = light.position - lit.position;
  let distance_squared: f32 = dot(offset, offset);

  if (distance_squared > light.range_squared) {
    return 0.0;
  }

  let toward: vec3<f32> = select(
    offset,
    offset * sqrt(1.0 / distance_squared),
    distance_squared > LEAST_SQUARED_LENGTH,
  );
  let cosine: f32 = dot(toward, lit.normal);

  if (cosine <= 0.0) {
    return 0.0;
  }

  let distance: f32 = sqrt(distance_squared);
  let attenuation: f32 = light.attenuation.x + light.attenuation.y * distance + light.attenuation.z * distance_squared;
  let passed: f32 = cosine * light.energy * trace(lifted, toward, distance, lit.skip, RULES);

  if (role == ROLE_RGB) {
    return passed * (1.0 / attenuation - distance * light.falloff);
  }

  return passed / attenuation;
}

@compute @workgroup_size(CLUSTER_LANES)
fn cs_light(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) lane: u32) {
  let cluster: Cluster = clusters[group.x];

  if (lane >= cluster.point_count) {
    return;
  }

  let lit: Point = points[cluster.first_point + lane];
  let lifted: vec3<f32> = lit.position + lit.normal * POINT_LIFT;
  let hemi_start: u32 = cluster.rgb_count;
  let sun_start: u32 = hemi_start + cluster.hemi_count;
  let light_count: u32 = sun_start + cluster.sun_count;
  var rgb: vec3<f32> = vec3<f32>(0.0);
  var hemi: f32 = 0.0;
  var sun: f32 = 0.0;

  for (var index: u32 = 0u; index < light_count; index++) {
    let light: Light = lights[cluster_lights[cluster.first_light + index]];

    if (index < hemi_start) {
      rgb += light.diffuse * gather(light, ROLE_RGB, lit, lifted);
    } else if (index < sun_start) {
      hemi += gather(light, ROLE_HEMI, lit, lifted);
    } else {
      sun += gather(light, ROLE_SUN, lit, lifted);
    }
  }

  colors[cluster.first_point + lane] = Color(array<f32, 3>(rgb.x, rgb.y, rgb.z), hemi, sun);
}
