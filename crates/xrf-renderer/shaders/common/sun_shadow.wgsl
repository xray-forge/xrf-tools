#import "common/depth_plane"
#import "generated/structs"

// The sun's shadow, read from its cascades' maps. The maps and their uniform are arguments, so each pass binds its own.

// Share of a map's side kept clear at its edges, so the filter never reads past the map.
const EDGE: f32 = 0.02;

// Distance from its centre, as a share of the map, at which the last cascade starts to fade out: the engine's `border`.
const BORDER: f32 = 0.4;

// Largest offset of a plant's point along its normal, in metres. The offset of a coarse cascade's texels would move the
// lookup out of a tuft and light its inside, with a step where two cascades meet.
const PLANT_OFFSET_MOST: f32 = 0.04;

// Metres of leaves over which the sun falls to one over e on its way to a plant's point (`cascade_through`). A reed or
// a leaf is thinner than a map's texel, so a lit-or-not comparison would flicker as it sways.
const PLANT_THROUGH_DEPTH: f32 = 1.2;

// First layer of the cascades' foliage, one a cascade (`SunShadowMaps::FOLIAGE_FROM`). These hold only the swaying
// trees, trunks and leaves alike, and a cascade's own layer only what casts a full shadow.
const FOLIAGE_LAYERS: u32 = 4u;

// Layer of a cascade without a translucent layer, `ShadowUniform::NO_LAYER`.
const NO_LAYER: u32 = 0xffffffffu;

// Steepest tilt at which a surface's plane is followed across a map, as the tangent of its angle from facing the sun
// (about 76 degrees). Past it the plane's depth changes too fast within a texel, and the offset alone keeps the surface
// lit.
const RECEIVER_SLOPE_MOST: f32 = 4.0;

// Texels the filter reaches each way, fixed by the pipeline so the filter's loops compile to a constant count; negative
// to use the shadows' uniform. With the uniform as their bound, the loops run several times slower on Vulkan.
override SUN_FILTER_REACH: i32 = -1;

// Whether each point is read from one cascade alone (`dithered_sun_cascade`), fixed by the pipeline so the blend of two
// compiles out. It needs a temporal resolve, which averages the dither into that blend.
override IS_SUN_CASCADE_DITHERED: bool = false;

// Least inset, as a share of its map, at which the next cascade is picked for a point. It keeps the point inside that
// map after its offset along the normal.
const DITHERED_INSET: f32 = 0.01;

// Returns the texels the filter reaches each way: the pipeline's when fixed, otherwise the uniform's.
fn sun_filter_reach(shadows: Shadows) -> i32 {
  return select(i32(shadows.filter_reach), SUN_FILTER_REACH, SUN_FILTER_REACH >= 0);
}

// Returns a texel's weight along one axis of the filter, `index` of `last + 1` texels, for a point `fraction` past the
// first's centre. The two edge texels share one weight, so a shadow's edge moves smoothly with the point.
fn filter_weight(index: i32, last: i32, fraction: f32) -> f32 {
  return select(select(1.0, fraction, index == last), 1.0 - fraction, index == 0);
}

// Returns the sun's share at a point by one cascade (`view`), from the `layer` of `maps`.
//
// It averages comparisons over the square of texels the filter reaches, weighted by `filter_weight` and gathered four
// at a time. `compare` counts a texel as lit when the reference is no farther from the sun than it. The last cascade
// fades out towards its far edge ahead of the camera, as in `accum_sun_far`.
//
// Each four are compared with the depth of the surface's own plane at their corner (`slope`, per texel across and down,
// from `cascade_slope`), so the filter does not read a slope as its own shadow. The plane's rise over the half texel
// from the corner is given to the light, which keeps a steep plane from shadowing itself.
fn cascade_lit(maps: texture_depth_2d_array, layer: u32, compare: sampler_comparison, shadows: Shadows, view: u32,
  clip: vec4<f32>, uv: vec2<f32>, slope: vec2<f32>) -> f32 {
  let reach: i32 = sun_filter_reach(shadows);
  let at: vec2<f32> = uv * shadows.resolution - 0.5;
  let first: vec2<f32> = floor(at) - f32(reach);
  let fraction: vec2<f32> = at - floor(at);
  let last: i32 = 2 * reach + 1;
  // Reversed depth rises towards the sun, so a raised reference is lit sooner.
  let residual: f32 = 0.5 * (abs(slope.x) + abs(slope.y));
  var total: f32 = 0.0;

  for (var y: i32 = 0; y < last; y += 2) {
    for (var x: i32 = 0; x < last; x += 2) {
      // Components of the gather about the corner: `w` is texel `(x, y)`, `z` is `(x + 1, y)`, `x` is `(x, y + 1)` and
      // `y` is `(x + 1, y + 1)`.
      let cell: vec2<f32> = first + vec2<f32>(f32(x), f32(y));
      let corner: vec2<f32> = (cell + 1.0) / shadows.resolution;
      // Depth of the surface's plane at that corner.
      let reference: f32 = clip.z + dot(slope, cell + 0.5 - at) + residual;
      let compared: vec4<f32> = textureGatherCompare(maps, compare, corner, layer, reference);
      let across: vec2<f32> = vec2<f32>(filter_weight(x, last, fraction.x), filter_weight(x + 1, last, fraction.x));
      let down: vec2<f32> = vec2<f32>(filter_weight(y, last, fraction.y), filter_weight(y + 1, last, fraction.y));

      total += dot(compared, vec4<f32>(across.x * down.y, across.y * down.y, across.y * down.x, across.x * down.x));
    }
  }

  let side: f32 = f32(2 * reach + 1);

  return faded_out(shadows, view, uv, total / (side * side));
}

// Returns the sun's share at a plant's point through one cascade's foliage, over the texels of `cascade_lit`. In place
// of a comparison, each texel gives the light left after the leaves between the point and its first leaf, which falls
// to one over e every `PLANT_THROUGH_DEPTH` metres.
fn cascade_through(maps: texture_depth_2d_array, shadows: Shadows, view: u32, clip: vec4<f32>, uv: vec2<f32>) -> f32 {
  let reach: i32 = sun_filter_reach(shadows);
  let at: vec2<f32> = uv * shadows.resolution - 0.5;
  let first: vec2<i32> = vec2<i32>(floor(at)) - reach;
  let fraction: vec2<f32> = at - floor(at);
  let last: i32 = 2 * reach + 1;
  let per_metre: f32 = cascade_depth_scale(shadows, view);
  let most: vec2<i32> = vec2<i32>(i32(shadows.resolution) - 1);
  var total: f32 = 0.0;

  for (var y: i32 = 0; y <= last; y++) {
    for (var x: i32 = 0; x <= last; x++) {
      let texel: vec2<i32> = clamp(first + vec2<i32>(x, y), vec2<i32>(0), most);
      // Reversed depth: a caster nearer the sun holds the larger value.
      let depth: f32 = max(textureLoad(maps, texel, FOLIAGE_LAYERS + view, 0) - clip.z, 0.0) / per_metre;
      let weight: f32 = filter_weight(x, last, fraction.x) * filter_weight(y, last, fraction.y);

      total += weight * exp(-depth / PLANT_THROUGH_DEPTH);
    }
  }

  let side: f32 = f32(2 * reach + 1);

  return faded_out(shadows, view, uv, total / (side * side));
}

// Returns the change of a cascade's depth per metre towards the sun.
fn cascade_depth_scale(shadows: Shadows, view: u32) -> f32 {
  let to_map: mat4x4<f32> = shadows.matrices[view];

  return length(vec3<f32>(to_map[0].z, to_map[1].z, to_map[2].z));
}

// Returns a cascade's share `lit` at a point, raised to one towards the last cascade's far edge ahead of the camera.
fn faded_out(shadows: Shadows, view: u32, uv: vec2<f32>, lit: f32) -> f32 {
  if (shadows.count != view + 1u) {
    return lit;
  }

  let ahead: vec4<f32> = shadows.matrices[view] * vec4<f32>(shadows.forward.xyz, 0.0);
  let offset: vec2<f32> = uv - 0.5;
  let is_ahead: bool = dot(offset, vec2<f32>(ahead.x, -ahead.y)) >= 0.0;
  let out: vec2<f32> = select(vec2<f32>(0.0), abs(offset), is_ahead);
  let kept: f32 = (1.0 - saturate((out.x - BORDER) / (0.5 - BORDER)))
    * (1.0 - saturate((out.y - BORDER) / (0.5 - BORDER)));

  return lit + (1.0 - lit) * (1.0 - kept);
}

// Returns the sun's share at a point by one tap of the first cascade that holds it, as in `accum_volumetric_sun`'s low
// filter, and one of its foliage. It ignores the translucent casters, and is one past every cascade.
fn sun_shadow_tap(maps: texture_depth_2d_array, shadows: Shadows, position: vec3<f32>) -> f32 {
  for (var view: u32 = 0u; view < min(shadows.count, 4u); view++) {
    let clip: vec4<f32> = shadows.matrices[view] * vec4<f32>(position, 1.0);
    let uv: vec2<f32> = vec2<f32>(clip.x * 0.5 + 0.5, clip.y * -0.5 + 0.5);

    if (all(uv > vec2<f32>(0.0)) && all(uv < vec2<f32>(1.0)) && clip.z > 0.0 && clip.z < 1.0) {
      let texel: vec2<i32> = vec2<i32>(uv * shadows.resolution);

      // Reversed depth: a texel nearer the sun holds the larger value.
      if (clip.z < textureLoad(maps, texel, view, 0)) {
        return 0.0;
      }

      return select(1.0 - shadows.foliage_strength, 1.0,
        clip.z >= textureLoad(maps, texel, FOLIAGE_LAYERS + view, 0));
    }
  }

  return 1.0;
}

// Returns whether a cascade's map holds a point.
fn is_sun_mapped(shadows: Shadows, position: vec3<f32>) -> bool {
  return sun_cascade(shadows, position) < min(shadows.count, 4u);
}

// Returns the first cascade whose map holds a point, or the cascades' count when none does.
fn sun_cascade(shadows: Shadows, position: vec3<f32>) -> u32 {
  let count: u32 = min(shadows.count, 4u);

  for (var view: u32 = 0u; view < count; view++) {
    let clip: vec4<f32> = shadows.matrices[view] * vec4<f32>(position, 1.0);
    let uv: vec2<f32> = vec2<f32>(clip.x * 0.5 + 0.5, clip.y * -0.5 + 0.5);

    if (all(uv > vec2<f32>(EDGE)) && all(uv < vec2<f32>(1.0 - EDGE)) && clip.z > 0.0 && clip.z < 1.0) {
      return view;
    }
  }

  return count;
}

// Returns how far inside a cascade's kept edge (`EDGE`) a point lies, as a share of the map, or a negative value when
// the cascade does not hold it.
fn cascade_inset(shadows: Shadows, view: u32, position: vec3<f32>) -> f32 {
  let clip: vec4<f32> = shadows.matrices[view] * vec4<f32>(position, 1.0);
  let uv: vec2<f32> = vec2<f32>(clip.x * 0.5 + 0.5, clip.y * -0.5 + 0.5);

  return select(-1.0, min(min(uv.x, uv.y), min(1.0 - uv.x, 1.0 - uv.y)) - EDGE, clip.z > 0.0 && clip.z < 1.0);
}

// Returns the cascade a point is read from alone: the first that holds it or, within its band (`blends`), the next one
// for a share of the `noise` from 0 to 1 that grows to all of it at the edge. Averaged over the noise, it is the blend
// of the two.
fn dithered_sun_cascade(shadows: Shadows, position: vec3<f32>, noise: f32) -> u32 {
  let nearest: u32 = sun_cascade(shadows, position);
  let next: u32 = nearest + 1u;

  if (next >= min(shadows.count, 4u)) {
    return nearest;
  }

  let is_near: bool = noise * shadows.blends[nearest] <= cascade_inset(shadows, nearest, position);

  return select(next, nearest, is_near || cascade_inset(shadows, next, position) < DITHERED_INSET);
}

// Returns the sun's share at a point: the first cascade from `nearest` on that holds it, blended into the next within
// its band (`blends`) at the edge, and one past every cascade.
//
// The point is moved along its shading `normal`, up to twice as far where the light grazes it, so a lit surface does
// not shadow itself. The filter follows the surface's `plane`, its geometric normal and never a bumped one, so a slope
// needs no larger offset and a fitting a few centimetres off a wall keeps its shadow. A caller whose normal is
// geometric passes it as both.
fn sun_shadow(maps: texture_depth_2d_array, compare: sampler_comparison, shadows: Shadows, position: vec3<f32>,
  normal: vec3<f32>, facing: f32, plane: vec3<f32>, nearest: u32) -> f32 {
  return sun_shadow_by(maps, compare, shadows, position, normal, facing, plane, nearest, false, true);
}

// Returns the sun's share on a plant, like `sun_shadow` but through the leaves before the point (`cascade_through`).
//
// A blade's normal is bent for its shading and gives no plane to follow, so the offset grows by each texel the filter
// reaches instead. Among the leaves it is at most `PLANT_OFFSET_MOST` in any cascade.
fn plant_sun_shadow(maps: texture_depth_2d_array, compare: sampler_comparison, shadows: Shadows, position: vec3<f32>,
  normal: vec3<f32>, facing: f32, nearest: u32) -> f32 {
  return sun_shadow_by(maps, compare, shadows, position, normal, facing, normal, nearest, true, true);
}

// Returns the sun's share on grass, like `plant_sun_shadow` without the translucent casters. Those are the grass
// itself, whose cards would blacken the tuft that cast them.
fn grass_sun_shadow(maps: texture_depth_2d_array, compare: sampler_comparison, shadows: Shadows, position: vec3<f32>,
  normal: vec3<f32>, facing: f32, nearest: u32) -> f32 {
  return sun_shadow_by(maps, compare, shadows, position, normal, facing, normal, nearest, true, false);
}

// Returns a surface's unit normal in the light's axes, the same in every cascade: across and up the maps in `xy`,
// towards the sun in `z`. A map's matrix is a scale times a rotation, so its normalised rows are those axes.
fn light_plane(shadows: Shadows, plane: vec3<f32>) -> vec3<f32> {
  let to_map: mat4x4<f32> = shadows.matrices[0];
  let across: vec3<f32> = vec3<f32>(to_map[0].x, to_map[1].x, to_map[2].x);
  let up: vec3<f32> = vec3<f32>(to_map[0].y, to_map[1].y, to_map[2].y);
  let toward: vec3<f32> = vec3<f32>(to_map[0].z, to_map[1].z, to_map[2].z);

  return vec3<f32>(dot(across, plane) / length(across), dot(up, plane) / length(up), dot(toward, plane) / length(toward));
}

// Returns the share of a plane's tilt to follow, for a plane from `light_plane`: one up to `RECEIVER_SLOPE_MOST`,
// falling as the light grazes past it.
fn plane_followed(lit_plane: vec3<f32>) -> f32 {
  return min(1.0, RECEIVER_SLOPE_MOST * lit_plane.z / max(length(lit_plane.xy), 1e-6));
}

// Returns the change of a plane's depth per texel across and down one cascade's map, for the share `followed` of its
// tilt. The plane is from `light_plane` and faces the sun.
fn cascade_slope(shadows: Shadows, view: u32, lit_plane: vec3<f32>, followed: f32) -> vec2<f32> {
  let to_map: mat4x4<f32> = shadows.matrices[view];
  let across: f32 = length(vec3<f32>(to_map[0].x, to_map[1].x, to_map[2].x));
  let up: f32 = length(vec3<f32>(to_map[0].y, to_map[1].y, to_map[2].y));
  let toward: f32 = cascade_depth_scale(shadows, view);
  // Clip space spans two across a map, with `y` up while the rows run down.
  let per_texel: vec2<f32> = vec2<f32>(2.0, -2.0) / shadows.resolution;

  return -lit_plane.xy / lit_plane.z * vec2<f32>(toward / across, toward / up) * per_texel * followed;
}

// Returns the sun's share for a surface or a plant (`is_plant`), with or without the translucent casters
// (`is_translucent_shaded`).
//
// - A surface follows its `plane` where the plane faces the sun and agrees with the shading normal, and is compared as
//   lit or not.
// - A plant follows no plane. Its offset is at most `PLANT_OFFSET_MOST` for the foliage and translucent layers, which
//   it stands in, and a surface's for the solid map, which holds no blades.
// - The offset grows by each texel the filter reaches, by the share of the plane that is not followed.
// - The foliage's layer then takes the foliage's strength of what it shadows (a plant's by `cascade_through`), and the
//   translucent layer its own.
fn sun_shadow_by(maps: texture_depth_2d_array, compare: sampler_comparison, shadows: Shadows, position: vec3<f32>,
  normal: vec3<f32>, facing: f32, plane: vec3<f32>, nearest: u32, is_plant: bool, is_translucent_shaded: bool) -> f32 {
  let lean: f32 = 1.0 + sqrt(1.0 - saturate(facing) * saturate(facing));
  var lit_plane: vec3<f32> = vec3<f32>(0.0, 0.0, 1.0);

  if (!is_plant) {
    lit_plane = light_plane(shadows, plane);
  }

  let is_followed: bool = !is_plant && lit_plane.z > 0.0 && dot(plane, normal) > RECEIVER_PLANE_AGREES;
  let followed: f32 = select(0.0, plane_followed(lit_plane), is_followed);
  let reaches: f32 = 1.0 + f32(sun_filter_reach(shadows)) * (1.0 - followed);
  var lit: f32 = 1.0;
  var is_blending: bool = false;
  var inset: f32 = 0.0;
  var band: f32 = 0.0;

  for (var view: u32 = nearest; view < min(shadows.count, 4u); view++) {
    let offset: f32 = shadows.bias * shadows.texels[view] * lean * reaches;
    let moved: vec3<f32> = position + normal * select(offset, min(offset, PLANT_OFFSET_MOST), is_plant);
    let clip: vec4<f32> = shadows.matrices[view] * vec4<f32>(moved, 1.0);
    let uv: vec2<f32> = vec2<f32>(clip.x * 0.5 + 0.5, clip.y * -0.5 + 0.5);
    let is_inside: bool = all(uv > vec2<f32>(EDGE)) && all(uv < vec2<f32>(1.0 - EDGE)) && clip.z > 0.0 && clip.z < 1.0;

    if (!is_inside) {
      // The next cascade does not hold it, so the one before is used alone.
      if (is_blending) {
        break;
      }

      continue;
    }

    var slope: vec2<f32> = vec2<f32>(0.0);

    if (is_followed) {
      slope = cascade_slope(shadows, view, lit_plane, followed);
    }

    var solid: vec4<f32> = clip;
    var solid_uv: vec2<f32> = uv;

    if (is_plant) {
      solid = shadows.matrices[view] * vec4<f32>(position + normal * offset, 1.0);
      solid_uv = vec2<f32>(solid.x * 0.5 + 0.5, solid.y * -0.5 + 0.5);
    }

    var view_lit: f32 = cascade_lit(maps, view, compare, shadows, view, solid, solid_uv, slope);

    if (view_lit > 0.0) {
      var past: f32;

      if (is_plant) {
        past = cascade_through(maps, shadows, view, clip, uv);
      } else {
        past = cascade_lit(maps, FOLIAGE_LAYERS + view, compare, shadows, view, clip, uv, slope);
      }

      view_lit *= 1.0 - shadows.foliage_strength * (1.0 - past);
    }

    let translucent: u32 = shadows.translucent_layers[view];

    if (is_translucent_shaded && translucent != NO_LAYER && view_lit > 0.0) {
      let past: f32 = cascade_lit(maps, translucent, compare, shadows, view, clip, uv, slope);

      view_lit *= 1.0 - shadows.translucent_strength * (1.0 - past);
    }

    if (is_blending) {
      // The next cascade's at the edge, the one before's at the band's inner side.
      return mix(view_lit, lit, saturate(inset / band));
    }

    lit = view_lit;
    inset = min(min(uv.x, uv.y), min(1.0 - uv.x, 1.0 - uv.y)) - EDGE;
    band = shadows.blends[view];

    // Blends only inside the band and where there is a next cascade.
    if (!IS_SUN_CASCADE_DITHERED && inset < band && shadows.count > view + 1u) {
      is_blending = true;
    } else {
      break;
    }
  }

  return lit;
}
