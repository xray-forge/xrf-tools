#import "common/camera"
#import "common/octahedral"
#import "common/reflection_end"
#import "common/gbuffer_flags"
#import "generated/structs"
#import "common/math"
#import "common/brdf"

// Screen-space reflection rays, and the material and specular terms of the surfaces they leave.
//
// A direction is drawn from a surface's GGX lobe and walked across the screen through a pyramid of the frame's nearest
// depth (`ray_walk`). The result is weighed by the split-sum environment BRDF, and a ray that meets nothing reads the
// prefiltered sky. The pyramid is an argument, so each pass binds its own.

// Largest difference between a screen's depth and a hit, as a share of the distance, for that screen to have shown the
// hit; and the fog past which a screen's colour holds too little of the point to remove the fog.
const SOURCE_DEPTH_TOLERANCE: f32 = 0.03;
const SOURCE_FOG_LIMIT: f32 = 0.98;

// Returns a point's light from the colour `shown` by a kept screen, with that screen's `fog` of `fog_color` removed.
fn source_unfogged(shown: vec3<f32>, fog: f32, fog_color: vec3<f32>) -> vec3<f32> {
  return max((shown - fog_color * fog) / (1.0 - fog), vec3<f32>(0.0));
}

// Reflectance head on of water, from its index of refraction of 1.33, and of a dry dielectric.
const COAT_F0: f32 = 0.02;
const DIELECTRIC_F0: f32 = 0.04;
// Least share of a puddle at a point for its water to be the reflecting surface.
const PUDDLE_LEAST: f32 = 0.01;
// Coarsest pyramid level a ray climbs to.
const RAY_TOP_LEVEL: i32 = 6;
// Most finest cells in a row a ray may spend behind a surface and still count as passing behind something thin. At the
// traced size a wire is a cell or two across and a twig a few, while a trunk or a wall is many.
const PASS_CELLS: u32 = 4u;
const RAY_FAR: f32 = 3.402823466e+38;
// Depth behind a surface at which a ray is judged, each in metres and then a share of its distance.
//
// Within `HIT_THICKNESS` the ray has met the surface. It is thin, so a ray aimed past a leaf or a cable goes past it.
// Within `PROBABLE_BEHIND` more, the surface is the probable hit, with a confidence that fades over that depth. Beyond
// it the miss chain takes over. A plant's band is a bush's depth (`PROBABLE_BEHIND_PLANT`), since its billboards stand
// in for a volume.
const HIT_THICKNESS: vec2<f32> = vec2<f32>(0.05, 0.005);
const PROBABLE_BEHIND: vec2<f32> = vec2<f32>(0.5, 0.03);
const PROBABLE_BEHIND_PLANT: vec2<f32> = vec2<f32>(1.5, 0.05);

// Returns the confidence that a walk which ended uncertain met the surface it first went behind, `behind` metres behind
// it and `distance` metres away. It is one within the hit `thickness` and fades to zero over the band past it.
fn probable_behind(behind: f32, thickness: f32, distance: f32, is_plant: bool) -> f32 {
  let band: vec2<f32> = select(PROBABLE_BEHIND, PROBABLE_BEHIND_PLANT, is_plant);

  return 1.0 - smoothstep(thickness, thickness + band.x + distance * band.y, behind);
}

// Returns a view space point on the screen: texture coordinates, then reversed depth.
fn ray_screen_point(view: vec3<f32>) -> vec3<f32> {
  let clip: vec4<f32> = camera.projection * vec4<f32>(view, 1.0);
  let ndc: vec3<f32> = clip.xyz / clip.w;

  return vec3<f32>(ndc.xy * vec2<f32>(0.5, -0.5) + 0.5, ndc.z);
}

// Returns the view space point at a screen point.
fn ray_view_point(screen: vec3<f32>) -> vec3<f32> {
  return camera_view_position(screen.xy * camera.viewport.xy, max(screen.z, 1e-7));
}

// Draws a microfacet normal about +z from the GGX distribution of visible normals (Heitz 2018), seen from `view`, from
// a lobe's `alpha` and two uniform numbers.
fn ggx_visible_normal(view: vec3<f32>, alpha: f32, numbers: vec2<f32>) -> vec3<f32> {
  let stretched: vec3<f32> = normalize(vec3<f32>(alpha * view.x, alpha * view.y, view.z));
  let length_squared: f32 = dot(stretched.xy, stretched.xy);
  let first: vec3<f32> = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-stretched.y, stretched.x, 0.0) *
    inverseSqrt(max(length_squared, 1e-12)), length_squared > 0.0);
  let second: vec3<f32> = cross(stretched, first);
  let radius: f32 = sqrt(numbers.x);
  let angle: f32 = 2.0 * PI * numbers.y;
  let across: f32 = radius * cos(angle);
  let mixed: f32 = 0.5 * (1.0 + stretched.z);
  let along: f32 = (1.0 - mixed) * sqrt(1.0 - across * across) + mixed * radius * sin(angle);
  let normal: vec3<f32> = across * first + along * second +
    sqrt(max(0.0, 1.0 - across * across - along * along)) * stretched;

  return normalize(vec3<f32>(alpha * normal.x, alpha * normal.y, max(0.0, normal.z)));
}

// Returns a ray's direction from a surface in view space: the view reflected about a microfacet normal drawn from the
// lobe at `alpha`, or about the surface's own normal when it is a mirror.
fn reflected_direction(toward: vec3<f32>, normal: vec3<f32>, alpha: f32, numbers: vec2<f32>) -> vec3<f32> {
  if (alpha < 1e-4) {
    return reflect(toward, normal);
  }

  let tangent: vec3<f32> = select(
    normalize(vec3<f32>(normal.y, -normal.x, 0.0)),
    normalize(vec3<f32>(0.0, -normal.z, normal.y)),
    abs(normal.z) > 0.0,
  );
  let bitangent: vec3<f32> = cross(normal, tangent);
  let basis: mat3x3<f32> = mat3x3<f32>(tangent, bitangent, normal);
  // In the surface's frame, towards the camera.
  let view: vec3<f32> = -toward * basis;
  let microfacet: vec3<f32> = ggx_visible_normal(view, alpha, numbers);

  return basis * reflect(-view, microfacet);
}

// Returns the ray's distance to the edge of the cell it starts in, so it does not meet its own surface.
fn ray_first_cell(origin: vec3<f32>, direction: vec3<f32>, inverse: vec3<f32>, cells: vec2<f32>, floor_offset: vec2<f32>,
  nudge: vec2<f32>) -> f32 {
  let plane: vec2<f32> = (floor(cells * origin.xy) + floor_offset) / cells + nudge;
  let along: vec2<f32> = plane * inverse.xy - origin.xy * inverse.xy;

  return min(along.x, along.y);
}

// Returns the nearest depth stored at a cell of a level, clamped to the level's edges.
fn ray_cell_depth(pyramid: texture_2d<f32>, cell: vec2<i32>, level: i32) -> f32 {
  let size: vec2<i32> = vec2<i32>(textureDimensions(pyramid, level));

  return textureLoad(pyramid, clamp(cell, vec2<i32>(0), size - 1), level).x;
}

// Returns whether a tile of the frame shows only sky. `side` is its texels a side, a power of two within the pyramid's
// levels. At the frame's far edges a sky tile may count as drawn, since its cell also covers texels past the edge, but
// never the other way round.
fn is_sky_tile(pyramid: texture_2d<f32>, tile: vec2<u32>, side: u32) -> bool {
  let level: i32 = min(i32(firstTrailingBit(side)), i32(textureNumLevels(pyramid)) - 1);

  return ray_cell_depth(pyramid, vec2<i32>(tile), level) <= 0.0;
}

// Result of `ray_walk`: the screen position where the ray ended, and whether it met a surface.
struct RayWalk {
  position: vec3<f32>,
  is_met: bool,
  // End reason (`common/reflection_end`).
  end: u32,
  // Metres the ray stood behind the surface, zero where it crossed into it.
  behind: f32,
};

// Walks a ray from a screen point along a screen direction through the pyramid of nearest depth, over at most
// `crossings` cells: the standard hierarchical traversal.
//
// 1. In front of a cell's nearest depth, the ray moves to the cell's far edge and climbs a level, so empty space takes
//    few steps.
// 2. Behind it, the ray descends a level without moving, until it stands behind one texel's surface at the finest
//    level.
// 3. There it has met the surface if it lies behind it by at most `thickness` (metres, then a share of the distance).
// 4. Further behind, it goes on for up to `PASS_CELLS` finest cells, to pass a wire or a twig. If it is still behind,
//    the walk ends uncertain where it first went behind, and the miss chain takes over.
//
// With `are_plants_met`, a ray behind a plant's texel in `marks`, the G-buffer's material, has met it, since the texel
// stands for a volume.
fn ray_walk(pyramid: texture_2d<f32>, marks: texture_2d<f32>, are_plants_met: bool, origin: vec3<f32>,
  direction: vec3<f32>, crossings: u32, thickness: vec2<f32>) -> RayWalk {
  let screen: vec2<f32> = camera.viewport.xy;
  let inverse: vec3<f32> = select(vec3<f32>(RAY_FAR), 1.0 / direction, direction != vec3<f32>(0.0));
  var level: i32 = 0;
  var cells: vec2<f32> = screen;
  // Slightly past each cell's edge, so a step lands inside the next.
  let nudge: vec2<f32> = select(vec2<f32>(0.005), vec2<f32>(-0.005), direction.xy < vec2<f32>(0.0)) / screen;
  let floor_offset: vec2<f32> = select(vec2<f32>(1.0), vec2<f32>(0.0), direction.xy < vec2<f32>(0.0));
  var along: f32 = ray_first_cell(origin, direction, inverse, cells, floor_offset, nudge);
  var position: vec3<f32> = origin + along * direction;
  var count: u32 = 0u;
  // Whether the last step landed on a cell's depth plane, so the ray crossed into the surface instead of entering the
  // cell behind it.
  var was_depth_crossed: bool = false;
  // Finest cells in a row spent behind a surface, and the point where the ray first went behind.
  var passed: u32 = 0u;
  var uncertain: RayWalk = RayWalk(position, false, END_UNCERTAIN, 0.0);

  while (count < crossings && level >= 0) {
    // Past its reach or the far plane, or off the screen, there is nothing left to meet.
    if (along >= 1.0 || position.z <= 0.0) {
      return RayWalk(position, false, END_FAR, 0.0);
    }

    if (any(position.xy < vec2<f32>(0.0)) || any(position.xy > vec2<f32>(1.0))) {
      return RayWalk(position, false, END_OFF_SCREEN, 0.0);
    }

    let at: vec2<f32> = cells * position.xy;
    let surface: f32 = ray_cell_depth(pyramid, vec2<i32>(at), level);
    let is_above: bool = surface < position.z;

    if (!is_above) {
      // At the finest level the thickness decides whether the ray met the texel's surface. Above it, the nearest depth
      // may belong to another texel, so the ray must descend.
      if (level == 0) {
        let shown: vec3<f32> = ray_view_point(vec3<f32>(position.xy, surface));
        let ray: vec3<f32> = ray_view_point(position);
        let behind: f32 = shown.z - ray.z;
        let reach: f32 = thickness.x - shown.z * thickness.y;

        if (behind <= reach) {
          return RayWalk(vec3<f32>(position.xy, surface), true, select(END_MET_THICK, END_MET_CROSSED, was_depth_crossed),
            max(behind, 0.0));
        }

        if (are_plants_met) {
          let texel: vec2<i32> = clamp(vec2<i32>(at), vec2<i32>(0), vec2<i32>(textureDimensions(marks)) - 1);

          if (has_gbuffer_flag(textureLoad(marks, texel, 0).a, GBUFFER_FLAG_PLANT)) {
            return RayWalk(vec3<f32>(position.xy, surface), true, END_MET_THICK, behind);
          }
        }

        // Further behind: on past a thin surface, or uncertain where the ray stays behind.
        if (passed == 0u) {
          uncertain = RayWalk(position, false, END_UNCERTAIN, behind);
        }

        passed++;

        if (passed > PASS_CELLS) {
          return uncertain;
        }
      } else {
        level -= 1;
        cells *= 2.0;
        count++;

        continue;
      }
    } else {
      passed = 0u;
    }

    // Moves to the cell's far edge, or onto its depth plane if that is nearer, and climbs a level, since nearby cells
    // are likely empty too. With reversed depth the plane stops only a ray going away from the camera.
    let plane: vec2<f32> = (floor(at) + floor_offset) / cells + nudge;
    var crossing: vec3<f32> = vec3<f32>(plane, surface) * inverse - origin * inverse;

    crossing.z = select(RAY_FAR, crossing.z, direction.z < 0.0 && is_above);

    let nearest: f32 = min(min(crossing.x, crossing.y), crossing.z);

    was_depth_crossed = bitcast<u32>(nearest) == bitcast<u32>(crossing.z);
    along = max(along, nearest);
    position = origin + along * direction;

    if (was_depth_crossed) {
      // At the finest level the depth plane is the surface itself.
      if (level == 0) {
        return RayWalk(vec3<f32>(position.xy, surface), true, END_MET_CROSSED, 0.0);
      }

      level -= 1;
      cells *= 2.0;
    } else if (level < RAY_TOP_LEVEL) {
      level += 1;
      cells *= 0.5;
    }

    count++;
  }

  return RayWalk(position, false, END_SPENT, 0.0);
}

// Ranges of gloss and of the material's metal share over which a surface turns from a dielectric to a metal.
//
// A material table holds no metalness, only the lighting model a surface blends between: `material.z` read back as a
// material is 2 to 3 for Phong to Metal and 3 to 4 for Metal to Oren-Nayar. That was authored for its look, so both
// ranges must agree. Glass and polished paint under Blinn-Phong never turn metal, and a rough wall tagged a fifth metal
// stays a dielectric.
const METAL_GLOSS: vec2<f32> = vec2<f32>(0.6, 0.9);
const METAL_TAGGED: vec2<f32> = vec2<f32>(0.45, 0.55);

// Scale and limit of `geometric_variance`: one over pi, and a share of the lobe's alpha squared under which the
// roughness stays traceable.
const GEOMETRIC_SCALE: f32 = 0.318;
const GEOMETRIC_MOST: f32 = 0.04;

// Returns the variance of the G-buffer normal across a pixel, as a slope's, from its differences to the next texel each
// way (an independent take on Kaplanyan's 2016 stable specular highlights, his two sigma squared).
//
// It widens the lobe over a bumpy normal map seen at grazing angles, which would otherwise sparkle.
fn geometric_variance(normals: texture_2d<f32>, texel: vec2<i32>) -> f32 {
  let last: vec2<i32> = vec2<i32>(textureDimensions(normals)) - 1;
  let here: vec3<f32> = octahedral_decode(textureLoad(normals, texel, 0).xy);
  let across: vec3<f32> = octahedral_decode(textureLoad(normals, min(texel + vec2<i32>(1, 0), last), 0).xy) - here;
  let down: vec3<f32> = octahedral_decode(textureLoad(normals, min(texel + vec2<i32>(0, 1), last), 0).xy) - here;

  return min(GEOMETRIC_SCALE * (dot(across, across) + dot(down, down)), GEOMETRIC_MOST);
}

// Metres of surface a pixel covers over which the mips filter away its normal map's bumps, from none to all, and the
// largest slope variance that replaces them. Without it, distant and grazing ground would mirror the sky.
const FOOTPRINT: vec2<f32> = vec2<f32>(0.02, 0.3);
const FOOTPRINT_MOST: f32 = 0.04;

// Returns the variance that replaces the bumps lost in a pixel's mipped normal, by the metres of surface it covers: its
// distance times the angle of a pixel, stretched by the grazing angle.
fn footprint_variance(normals: texture_2d<f32>, depth: texture_depth_2d, texel: vec2<i32>) -> f32 {
  let stored: f32 = textureLoad(depth, texel, 0);

  if (stored <= 0.0) {
    return 0.0;
  }

  let position: vec3<f32> = camera_view_position(vec2<f32>(texel) + 0.5, stored);
  let normal: vec3<f32> = normalize(octahedral_decode(textureLoad(normals, texel, 0).xy));
  let facing: f32 = max(dot(normal, -normalize(position)), 0.05);
  let footprint: f32 = -position.z * 2.0 / (camera.projection[1][1] * camera.viewport.y) / facing;

  return FOOTPRINT_MOST * smoothstep(FOOTPRINT.x, FOOTPRINT.y, footprint);
}

// Returns the variance that widens a surface's lobe beyond its gloss: the normal's across the pixel, and that of the
// bumps lost to mips except over a puddle's flat water.
fn surface_variance(normals: texture_2d<f32>, depth: texture_depth_2d, texel: vec2<i32>, puddle: f32) -> f32 {
  return geometric_variance(normals, texel) + footprint_variance(normals, depth, texel) * (1.0 - saturate(puddle));
}

// Returns the roughness of a surface's reflection lobe: `reflection_roughness` of the gloss, which includes the wet
// patch's wetness and puddles, widened by `variance` (Toksvig).
//
// The variance is a slope's and adds to the lobe's alpha squared.
fn traced_roughness(gloss: f32, variance: f32) -> f32 {
  let alpha: f32 = lobe_alpha(reflection_roughness(gloss));

  return sqrt(sqrt(alpha * alpha + max(variance, 0.0)));
}

// Returns the share of metal in a texture's material from the G-buffer's `material.z`, which holds
// `(material + 0.5) / 4` in 5 bits, as `material_slice` packs it. It rises from Phong to Metal, falls from Metal to
// Oren-Nayar, and is zero elsewhere.
fn material_metal(slice: f32) -> f32 {
  let material: f32 = slice * 4.0 - 0.5;

  return select(0.0, material - 2.0, material >= 2.0 && material < 3.0) +
    select(0.0, 4.0 - material, material >= 3.0 && material < 4.0);
}

// Returns how far a surface counts as metal: its gloss past `METAL_GLOSS`, where its material (`slice`, the G-buffer's
// `material.z`) is tagged metal.
fn metal_share(gloss: f32, slice: f32) -> f32 {
  return smoothstep(METAL_GLOSS.x, METAL_GLOSS.y, gloss) * smoothstep(METAL_TAGGED.x, METAL_TAGGED.y,
    material_metal(slice));
}

// Returns a surface's reflectance head on: a dielectric's, or water's as far as rain has `wetted` it, mixed towards its
// own colour by its share of `metal`, which shows through a film, then towards water's by the puddle's clear `coat`.
fn reflectance_head_on(albedo: vec3<f32>, metal: f32, wetted: f32, coat: f32) -> vec3<f32> {
  let dielectric: vec3<f32> = vec3<f32>(mix(DIELECTRIC_F0, COAT_F0, wetted));

  return mix(mix(dielectric, albedo, metal), vec3<f32>(COAT_F0), saturate(coat));
}

// GGX roughness of the material table's lighting models, in the order of their slices (Oren-Nayar, Blinn, Phong,
// metal). Their Blinn-Phong powers, 16, 24, 128 and 24, ignore the gloss. The roughness is the root of the alpha of a
// lobe of equal width, `α = √(2 / (n + 2))` (Walter et al. 2007; Lagarde and de Rousiers 2014).
const MATERIAL_LOBE_ROUGHNESS: vec4<f32> = vec4<f32>(0.5774, 0.5266, 0.3522, 0.5266);
// Reflectance head on of a dielectric with a gloss of one. The gloss is the specular's intensity, not its width, so it
// is read like Unreal's Specular input, `0.08 × specular`: the common 0.04 at a gloss of a half.
const GLOSS_REFLECTANCE: f32 = 0.08;

// Returns the roughness of a material's lobe from its slice of the material table, interpolated between two slices. The
// last wraps to the first, as in the table's sampler.
fn material_lobe_roughness(slice: f32) -> f32 {
  let material: f32 = slice * 4.0 - 0.5;
  let below: i32 = i32(floor(material));
  let lower: f32 = MATERIAL_LOBE_ROUGHNESS[((below % 4) + 4) % 4];
  let upper: f32 = MATERIAL_LOBE_ROUGHNESS[((below + 1) % 4 + 4) % 4];

  return mix(lower, upper, material - floor(material));
}

// Water over a surface: the share a puddle covers, the share its clear coat does, the gloss that all wetting added, the
// share a film of water covers, the last two summed, how far rain has wetted the surface, and the strength of the
// water's reflections: one off a puddle, and where it reflects as water does.
struct WaterFilm {
  puddle: f32,
  coat: f32,
  gained: f32,
  film: f32,
  wetted: f32,
  strength: f32,
};

// Returns the water over a surface from its texels of the wet surface (`wet`) and the wet reach (`reach`), and the
// strength of the puddles' reflections (`puddle_strength`, `Lighting::reflection_cut`).
fn water_film(wet: vec4<f32>, reach: vec4<f32>, puddle_strength: f32) -> WaterFilm {
  return WaterFilm(wet.g, wet.r, reach.b, saturate(wet.r + reach.b), reach.a, mix(1.0, puddle_strength, wet.g));
}

// Material of a surface for every path that shades it: the reflections and their guides, combine, the sun and the
// lamps.
//
// `specular_weight` weighs the direct and the reflected specular. It is the strength of the water's reflections
// (`WaterFilm`), one on a dry surface, and under the shared BRDF falls where the reflectance is under 2%, the least of
// a real material. There it stands for the specular's shadowing (Unreal's `saturate(50 · F0)`; Karis, "Physically Based
// Shading on Mobile", 2014), so a surface with no gloss reflects nothing at any angle.
struct SurfaceMaterial {
  roughness: f32,
  head_on: vec3<f32>,
  specular_weight: f32,
};

// Share of its reflection that a wetted surface loses where its grain breaks the film of water. A puddle's water lies
// over the grain, and a metal reflects through the film, so neither loses any.
const BROKEN_FILM: f32 = 0.2;

// Roughness of a plant's lobe under the shared BRDF. A plant's normal is its clump's or its crown's, turned up, and
// not a leaf's, so a lobe about it would make a clump under a low sun one smooth surface seen edge on, its Fresnel
// paler than its leaves. At a roughness of one GGX's facets face every way alike, as leaves do.
const PLANT_ROUGHNESS: f32 = 1.0;

// Returns the material from a surface's G-buffer albedo and gloss (`albedo`), its texel of the G-buffer's material
// (`material`), the water over it and the variance that widens its lobe.
//
// The authored levels read the gloss as the lobe's width, and a wetted surface reflects as a broken film of water
// (`BROKEN_FILM`). The shared BRDF takes the width of the material table's own lobe (`material_lobe_roughness`) and
// reads the dry gloss, without the wetting's, as the specular's intensity (`GLOSS_REFLECTANCE`); water's smoothness and
// reflectance replace them where its film covers the surface. Read as a width there, a dry terrain gloss would look
// polished, and the wetting's gloss read as an intensity would reflect up to four times what water does. A plant's lobe
// is as wide as they get (`PLANT_ROUGHNESS`).
fn surface_material(albedo: vec4<f32>, material: vec4<f32>, water: WaterFilm, variance: f32,
  is_shared: bool) -> SurfaceMaterial {
  let slice: f32 = material.z;
  let gloss: f32 = albedo.a;
  let wet_roughness: f32 = traced_roughness(gloss, variance);

  if (!is_shared) {
    let metal: f32 = metal_share(gloss, slice);
    let broken: f32 = BROKEN_FILM * water.wetted * (1.0 - water.puddle) * (1.0 - metal);

    return SurfaceMaterial(wet_roughness, reflectance_head_on(albedo.rgb, metal, water.wetted, water.coat),
      water.strength * (1.0 - broken));
  }

  let dry: f32 = saturate(gloss - water.gained);
  let dielectric: vec3<f32> = vec3<f32>(GLOSS_REFLECTANCE * dry);
  let head_on: vec3<f32> = mix(mix(dielectric, albedo.rgb, metal_share(dry, slice)), vec3<f32>(COAT_F0), water.film);
  let roughness: f32 = select(mix(material_lobe_roughness(slice), wet_roughness, water.film), PLANT_ROUGHNESS,
    has_gbuffer_flag(material.a, GBUFFER_FLAG_PLANT));

  return SurfaceMaterial(roughness, head_on,
    saturate(50.0 * max(head_on.r, max(head_on.g, head_on.b))) * water.strength);
}

// Returns the share of the light along its reflection that a `surface` shows at the cosine `facing` of the view to its
// normal: the environment BRDF by the specular's weight. A weight over one still reflects no more than a mirror.
fn reflected_share(surface: SurfaceMaterial, facing: f32) -> vec3<f32> {
  let share: vec3<f32> = environment_brdf(surface.head_on, surface.roughness, facing) * surface.specular_weight;

  return select(share, saturate(share), surface.specular_weight > 1.0);
}

// Returns the material of the G-buffer's surface at a texel, from its `albedo` and `material` there and its texels of
// the wet surface (`wet`) and the wet reach (`reach`), with the strength of the puddles' reflections
// (`puddle_strength`).
//
// Under the shared BRDF only a film of water has a lobe the variance widens, so a dry surface skips its reads.
fn gbuffer_surface_material(normals: texture_2d<f32>, depth: texture_depth_2d, texel: vec2<i32>, albedo: vec4<f32>,
  material: vec4<f32>, wet: vec4<f32>, reach: vec4<f32>, puddle_strength: f32,
  is_shared: bool) -> SurfaceMaterial {
  let water: WaterFilm = water_film(wet, reach, puddle_strength);
  var variance: f32 = 0.0;

  if (!is_shared || water.film > 0.0) {
    variance = wet.a + surface_variance(normals, depth, texel, wet.g);
  }

  return surface_material(albedo, material, water, variance, is_shared);
}

// Surface as the BRDF (`common/brdf`) shades it: its material, and `white`, its lobe's directional albedo for white.
struct BrdfSurface {
  roughness: f32,
  head_on: vec3<f32>,
  specular_weight: f32,
  white: f32,
};

// Returns the surface of a `material` seen at the cosine `facing` of the view to its normal, from the split-sum table.
fn brdf_surface(table: texture_2d<f32>, material: SurfaceMaterial, facing: f32) -> BrdfSurface {
  let split: vec2<f32> = brdf_table_split(table, material.roughness, saturate(facing));

  return BrdfSurface(material.roughness, material.head_on, material.specular_weight, split.x + split.y);
}

// Angular radius of the sun in radians, which widens its glint's lobe so a mirror shows a disc; and the largest share
// of the sun's light in a glint, a sixteenth of the half float's range, so a mirror's peak does not overflow.
const SUN_ANGULAR_RADIUS: f32 = 0.00465;
const SUN_GLINT_MOST: f32 = 4096.0;

// Returns the share of the sun's light a surface reflects to the eye: GGX's lobe widened by the sun's disc, Smith's
// height-correlated visibility and Schlick's Fresnel, times the sun's cosine. `normal`, `to_eye` and `to_sun` share a
// space.
fn sun_glint(normal: vec3<f32>, to_eye: vec3<f32>, to_sun: vec3<f32>, roughness: f32, head_on: vec3<f32>) -> vec3<f32> {
  let lit: f32 = dot(normal, to_sun);
  let facing: f32 = dot(normal, to_eye);

  if (lit <= 0.0 || facing <= 0.0) {
    return vec3<f32>(0.0);
  }

  let half_way: vec3<f32> = normalize(to_sun + to_eye);
  let alpha: f32 = min(lobe_alpha(roughness) + SUN_ANGULAR_RADIUS, 1.0);
  let lobe: f32 = ggx_distribution(saturate(dot(normal, half_way)), alpha);
  let visibility: f32 = smith_visibility(lit, facing, alpha);
  let fresnel: vec3<f32> = schlick_fresnel(head_on, dot(to_eye, half_way));

  return min(vec3<f32>(lobe * visibility * lit), vec3<f32>(SUN_GLINT_MOST)) * fresnel;
}

// Returns the share of the sky a surface's reflection sees, from the sky's visibility (baked and screen occlusion
// together), roughness and facing, by Lagarde and de Rousiers. A rough surface's lobe is occluded like its hemisphere,
// and a mirror's only at grazing views.
fn specular_occlusion(facing: f32, occlusion: f32, roughness: f32) -> f32 {
  return saturate(pow(saturate(facing) + occlusion, exp2(-16.0 * roughness - 1.0)) - 1.0 + occlusion);
}

// Number of times a reflection re-aims through the reflection probe's depth, and the distance in metres past which a
// texel counts as sky.
const PARALLAX_STEPS: u32 = 3u;
const PARALLAX_FAR: f32 = 1000.0;

// Returns the direction in which a reflection reads the reflection probe: from the cube's centre through the point the
// ray would meet, so near objects keep their place as the camera moves.
//
// `origin` is the reflecting point's offset from the camera and `direction` the ray's, both in renderer space. The
// cube's first mip holds each texel's metres from the camera, zero for the sky. Each re-aim projects the depth read
// along the last aim onto the ray. Over the sky, or without a depth, the ray's own direction is returned.
fn reflection_probe_direction(cube: texture_cube<f32>, cube_sampler: sampler, origin: vec3<f32>, direction: vec3<f32>) -> vec3<f32> {
  var aim: vec3<f32> = direction;
  var along: f32 = textureSampleLevel(cube, cube_sampler, aim, 0.0).a;

  if (along <= 0.0 || along >= PARALLAX_FAR) {
    return direction;
  }

  for (var step: u32 = 0u; step < PARALLAX_STEPS; step++) {
    aim = normalize(origin + direction * along);

    let depth: f32 = textureSampleLevel(cube, cube_sampler, aim, 0.0).a;

    if (depth <= 0.0 || depth >= PARALLAX_FAR) {
      return aim;
    }

    along = max(dot(aim * depth - origin, direction), 0.0);
  }

  return normalize(origin + direction * along);
}

// Returns the sky for a reflection that meets nothing, along a renderer-space direction. The prefiltered cube's mip
// follows the roughness, with its last mip at roughness one.
fn prefiltered_sky(cube: texture_cube<f32>, cube_sampler: sampler, direction: vec3<f32>, roughness: f32) -> vec3<f32> {
  let last: f32 = f32(textureNumLevels(cube) - 1u);

  return textureSampleLevel(cube, cube_sampler, direction, saturate(roughness) * last).rgb;
}

// Returns the roughness of a surface's reflection lobe from its gloss. A terrain typically runs from no gloss on bare
// ground to about 0.37 on asphalt (roughness 0.15); the wet film's 0.43 gives 0.12 and a puddle's 0.74 gives 0.02.
fn reflection_roughness(gloss: f32) -> f32 {
  let rough: f32 = 1.0 - sqrt(saturate(gloss));

  return rough * rough;
}

// Luminance weights of the reflections, Rec. 601's.
const LUMINANCE: vec3<f32> = vec3<f32>(0.299, 0.587, 0.114);
// Largest luminance of what a ray meets, so a lamp's glass or a sunlit highlight does not flare in reflections.
const RADIANCE_LIMIT: f32 = 6.0;

// Returns a colour's luminance for weighing and limiting traced reflections, at least 0.001. It uses Rec. 601's
// weights, unlike `common/luminance`.
fn traced_luminance(colour: vec3<f32>) -> f32 {
  return max(dot(colour, LUMINANCE), 0.001);
}

// Returns the fog along a path of `length` metres between two points, without the camera's own offset. A reflection
// gathers it from what it reflects to the surface, and combine then fogs the surface from the camera.
fn path_fog(state: Lighting, length: f32) -> f32 {
  return saturate(length * state.fog.y) * state.fog_color.w;
}

// Requests traced by a workgroup of the reflections' scene pass, by which a listing pass counts its dispatch.
const TRACE_REQUEST_WORKGROUP: u32 = 64u;
// Word of a list's head that holds the wait its pixels stretch their turns by; the share of the list's room that wait
// keeps the requests to; and the longest wait.
const TRACE_REQUEST_WAIT: u32 = 4u;
const TRACE_REQUEST_FILL: f32 = 0.85;
const TRACE_REQUEST_WAIT_MOST: u32 = 16u;

// Bit of a request's `hit_end` that marks the water's reflection. Its hit is written tonemapped, like the scene the
// water reads, with the distance along the view as its length and no end reason.
const TRACE_REQUEST_WATER: u32 = 0x80000000u;
// First bit in `hit_end` of the corners of a surface pixel's quad that take its answer under the reflections' ray
// budgets, one bit a corner; and the mask of the end reason below it.
const TRACE_REQUEST_MATES_SHIFT: u32 = 8u;
const TRACE_REQUEST_REASON: u32 = 0xffu;

// Returns a request's ray origin, stored as three floats so a request needs no vector alignment.
fn trace_request_origin(origin: array<f32, 3>) -> vec3<f32> {
  return vec3<f32>(origin[0], origin[1], origin[2]);
}

fn pack_trace_request_origin(origin: vec3<f32>) -> array<f32, 3> {
  return array<f32, 3>(origin.x, origin.y, origin.z);
}

// Returns the sky's share of a water's request, a half float in the low half of `hit_end`. It scales the sky used where
// the ray meets nothing.
fn trace_request_sky_share(hit_end: u32) -> f32 {
  return unpack2x16float(hit_end & 0xffffu).x;
}
