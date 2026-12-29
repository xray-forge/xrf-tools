// Shore of a puddle, where ground turns into water: how far each part of the wet look has set in by how far the ground
// lies under the waterline, and the water's colour by its depth.

// Ranges over which each part sets in, widest first, as shares of the relief's depth under the waterline, less than
// zero above it: the ground is waterlogged, a film smooths it, the water levels its bumps, and open water reflects. The
// last is how far under the water loses the shore's own roughness and thinner coat.
const SHORE_SOAKED: vec2<f32> = vec2<f32>(-0.7, -0.05);
const SHORE_FILMED: vec2<f32> = vec2<f32>(-0.25, 0.0);
const SHORE_LEVELLED: vec2<f32> = vec2<f32>(-0.12, 0.08);
const SHORE_OPEN: vec2<f32> = vec2<f32>(-0.05, 0.12);
const SHORE_DEEP: vec2<f32> = vec2<f32>(0.0, 0.6);

// How far each part of a puddle's look has set in at a point, from 0 to 1.
struct PuddleShore {
  soaked: f32,
  filmed: f32,
  levelled: f32,
  open: f32,
  deep: f32,
};

// Returns the shore at a point `submerged` under the waterline, a share of the relief's depth. `blur` is how much of
// that depth a pixel covers, which widens every range, so a far shore does not shimmer.
fn puddle_shore(submerged: f32, blur: f32) -> PuddleShore {
  return PuddleShore(
    shore_share(SHORE_SOAKED, submerged, blur),
    shore_share(SHORE_FILMED, submerged, blur),
    shore_share(SHORE_LEVELLED, submerged, blur),
    shore_share(SHORE_OPEN, submerged, blur),
    shore_share(SHORE_DEEP, submerged, blur),
  );
}

// Returns how far a point is through one range of the shore.
fn shore_share(range: vec2<f32>, submerged: f32, blur: f32) -> f32 {
  return smoothstep(range.x - blur, range.y + blur, submerged);
}

// Look of a puddle: the factor on its floor's albedo and the metres of water over which the floor comes to it; the
// absorption of its muddy water per metre, strongest in blue; and the share of the ground's own colour that silt
// scatters back in the floor's place. A puddle reads as a dark neutral grey, neither brown nor black.
const PUDDLE_TINT: vec3<f32> = vec3<f32>(0.32, 0.31, 0.3);
const PUDDLE_SHOAL: f32 = 0.006;
const PUDDLE_ABSORPTION: vec3<f32> = vec3<f32>(1.5, 2.2, 3.5);
const PUDDLE_SILT: vec3<f32> = vec3<f32>(0.45, 0.42, 0.38);

// Returns the factor on the albedo under `depth` metres of a puddle's water. It starts from that of the wet `ground`
// beside the water, so that a shore shows no step.
fn puddle_colour(ground: vec3<f32>, depth: f32) -> vec3<f32> {
  // Light that reaches the floor and returns, with the silt's share in place of the rest.
  let through: vec3<f32> = exp(-PUDDLE_ABSORPTION * 2.0 * depth);
  let floor_colour: vec3<f32> = mix(ground, PUDDLE_TINT, smoothstep(0.0, PUDDLE_SHOAL, depth));

  return mix(PUDDLE_SILT, floor_colour * through, through);
}
