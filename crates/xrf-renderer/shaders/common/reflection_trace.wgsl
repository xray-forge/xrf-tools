#import "common/camera"
#import "common/octahedral"
#import "common/reflection_end"
#import "generated/structs"
#import "common/math"
#import "common/brdf"

// Screen-space reflection rays: a reflected direction drawn from a surface's GGX lobe, walked across the screen up and
// down a pyramid of the frame's nearest depth, skipping whole cells it passes over and stepping down where it meets a
// surface, until it stands behind one texel's surface at the finest level, met within a thin thickness or uncertain
// beyond it; and the specular a surface shows of what it reflects in screen space, the split-sum environment BRDF over
// its reflectance head on and roughness, which combine weighs the reflection by and the trace gates by alike, with the
// prefiltered sky it reads where a ray meets nothing. The pyramid is passed in, so each pass binds it where it likes.

// The share of its distance a screen's depth may stand off a hit for that screen to have shown it, and the fog past
// which a screen's colour holds too little of the point to take the fog off.
const SOURCE_DEPTH_TOLERANCE: f32 = 0.03;
const SOURCE_FOG_LIMIT: f32 = 0.98;

// The light a kept screen showed a point by once that screen's `fog` towards it, of `fog_color`, is taken off.
fn source_unfogged(shown: vec3<f32>, fog: f32, fog_color: vec3<f32>) -> vec3<f32> {
  return max((shown - fog_color * fog) / (1.0 - fog), vec3<f32>(0.0));
}

// Water's reflectance head on, from its index of refraction of 1.33, and a dry dielectric's.
const COAT_F0: f32 = 0.02;
const DIELECTRIC_F0: f32 = 0.04;
// The least of a puddle a point is for its water to be the surface a reflection leaves: level under its rings for the
// denoiser, its normal the trace's block's.
const PUDDLE_LEAST: f32 = 0.01;
// The pyramid's coarsest level a ray climbs to.
const RAY_TOP_LEVEL: i32 = 6;
// Finest cells a ray may stand behind a surface in a row and still be passing behind something thin: a wire or a
// lattice bar is a cell or two across at the traced size, a twig a few; a trunk or a wall is many.
const PASS_CELLS: u32 = 4u;
const RAY_FAR: f32 = 3.402823466e+38;
// Metres behind a surface a ray may lie, and what of its distance more, and still have met it: thin, so a leaf stays a
// leaf, a cable a line, and a ray aimed past its edge goes past it; further behind, the walk ends uncertain. Within
// `PROBABLE_BEHIND` more (metres, then a share of the distance: a wall met at a glancing step) the surface it stands
// behind is the probable answer, its colour taken with a confidence fading over that depth; beyond it the ray has
// passed something standing between, and the miss chain answers. Behind a plant the band is a bush's depth
// (`PROBABLE_BEHIND_PLANT`): its blades are billboards standing in for a volume, a ray from the ground under a bush
// leaves a metre behind its front, and behind a blade is mostly more bush.
const HIT_THICKNESS: vec2<f32> = vec2<f32>(0.05, 0.005);
const PROBABLE_BEHIND: vec2<f32> = vec2<f32>(0.5, 0.03);
const PROBABLE_BEHIND_PLANT: vec2<f32> = vec2<f32>(1.5, 0.05);

// How far a walk that ended uncertain, `behind` metres behind the surface where it first went behind, met that
// surface `distance` metres off: one within the walk's hit `thickness` there, fading to none over the band past it (a
// plant's deeper).
fn probable_behind(behind: f32, thickness: f32, distance: f32, is_plant: bool) -> f32 {
  let band: vec2<f32> = select(PROBABLE_BEHIND, PROBABLE_BEHIND_PLANT, is_plant);

  return 1.0 - smoothstep(thickness, thickness + band.x + distance * band.y, behind);
}

// A point on the screen: texture coordinates, then the stored depth, reversed.
fn ray_screen_point(view: vec3<f32>) -> vec3<f32> {
  let clip: vec4<f32> = camera.projection * vec4<f32>(view, 1.0);
  let ndc: vec3<f32> = clip.xyz / clip.w;

  return vec3<f32>(ndc.xy * vec2<f32>(0.5, -0.5) + 0.5, ndc.z);
}

// The view space point at a screen point.
fn ray_view_point(screen: vec3<f32>) -> vec3<f32> {
  return camera_view_position(screen.xy * camera.viewport.xy, max(screen.z, 1e-7));
}

// A microfacet normal drawn from the GGX distribution of visible normals (Heitz 2018) about +z, seen from `view`, with
// a roughness `alpha` and two uniform numbers.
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

// The direction a ray from a surface leaves in, in view space: the view's reflection about a microfacet normal drawn
// from the surface's lobe at `alpha` (`lobe_alpha` of its roughness), or about its own normal where it is a mirror.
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
  // Into the surface's frame, the view towards the camera.
  let view: vec3<f32> = -toward * basis;
  let microfacet: vec3<f32> = ggx_visible_normal(view, alpha, numbers);

  return basis * reflect(-view, microfacet);
}

// Where a ray first crosses the edge of the cell it starts in at a level, so it does not meet its own surface.
fn ray_first_cell(origin: vec3<f32>, direction: vec3<f32>, inverse: vec3<f32>, cells: vec2<f32>, floor_offset: vec2<f32>,
  nudge: vec2<f32>) -> f32 {
  let plane: vec2<f32> = (floor(cells * origin.xy) + floor_offset) / cells + nudge;
  let along: vec2<f32> = plane * inverse.xy - origin.xy * inverse.xy;

  return min(along.x, along.y);
}

// The nearest depth stored at a cell of a level, none outside it.
fn ray_cell_depth(pyramid: texture_2d<f32>, cell: vec2<i32>, level: i32) -> f32 {
  let size: vec2<i32> = vec2<i32>(textureDimensions(pyramid, level));

  return textureLoad(pyramid, clamp(cell, vec2<i32>(0), size - 1), level).x;
}

// Whether a tile of the frame shows the sky alone, `side` texels a side, a power of two the pyramid's levels reach: the
// nearest depth over it is none. At the frame's far edges the tile's cell stands over the texels past it too, so a tile
// there may read as drawn where only they are, never the other way.
fn is_sky_tile(pyramid: texture_2d<f32>, tile: vec2<u32>, side: u32) -> bool {
  let level: i32 = min(i32(firstTrailingBit(side)), i32(textureNumLevels(pyramid)) - 1);

  return ray_cell_depth(pyramid, vec2<i32>(tile), level) <= 0.0;
}

// Where a ray from a screen point along a screen direction ends against the frame's nearest depth, walked over at most
// `crossings` cells of the pyramid: the standard hierarchical traversal. At each step the ray stands in a cell of some
// level; in front of the cell's nearest depth it moves to the cell's far edge and climbs a level, so empty space is
// crossed in few steps; behind it, it descends a level without moving, until at the finest level it stands behind one
// texel's surface. There it has met the surface where it lies behind it by no more than `thickness` (metres, then a
// share of the distance). Further behind, it has passed behind something nearer than what it went for: a wire, a
// lattice bar or a twig, which the ray goes on past, out from behind it within `PASS_CELLS` finest cells; or a wall,
// a hill or a bush's crown it stays behind, where nothing on the screen can say what it met, and the walk ends
// uncertain where it first went behind: the miss chain answers, never a guess from the pixels about it. Where the
// caller asks it (`are_plants_met`), a plant's texel (`marks`, the G-buffer's material) stands in for the volume of its
// crown or tuft, and a ray gone behind one has met it: a crown drawn a few texels wide is no wire to pass behind. Its
// second part is whether it met a surface, never where it left the screen, ran out of crossings or ended uncertain.
struct RayWalk {
  position: vec3<f32>,
  is_met: bool,
  // How it ended (`common/reflection_end`).
  end: u32,
  // Metres behind the surface it met the ray stood, none where it crossed into it.
  behind: f32,
};

fn ray_walk(pyramid: texture_2d<f32>, marks: texture_2d<f32>, are_plants_met: bool, origin: vec3<f32>,
  direction: vec3<f32>, crossings: u32, thickness: vec2<f32>) -> RayWalk {
  let screen: vec2<f32> = camera.viewport.xy;
  let inverse: vec3<f32> = select(vec3<f32>(RAY_FAR), 1.0 / direction, direction != vec3<f32>(0.0));
  var level: i32 = 0;
  var cells: vec2<f32> = screen;
  // A hair past each cell's edge, so a step lands inside the next.
  let nudge: vec2<f32> = select(vec2<f32>(0.005), vec2<f32>(-0.005), direction.xy < vec2<f32>(0.0)) / screen;
  let floor_offset: vec2<f32> = select(vec2<f32>(1.0), vec2<f32>(0.0), direction.xy < vec2<f32>(0.0));
  var along: f32 = ray_first_cell(origin, direction, inverse, cells, floor_offset, nudge);
  var position: vec3<f32> = origin + along * direction;
  var count: u32 = 0u;
  // Whether the last step landed on a cell's depth plane: the ray crossed into the surface rather than entering the
  // cell already behind it.
  var was_depth_crossed: bool = false;
  // Finest cells the ray has stood behind a surface in a row, and where it first went behind.
  var passed: u32 = 0u;
  var uncertain: RayWalk = RayWalk(position, false, END_UNCERTAIN, 0.0);

  while (count < crossings && level >= 0) {
    // Past its reach or the far plane, nothing is looked for; off the screen, there is nothing left to meet.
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
      // Behind the cell's nearest: at the finest level the ray stands behind one texel's surface, and the thickness
      // says whether it met it; above it, the cell holds nearer texels than the ray's, and only descending can tell.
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

        // Further behind: on past a thin surface to the cell's far edge, or uncertain where the ray stays behind.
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

    // In front of the cell's nearest, or passing behind a thin one: to its far edge, or onto its depth plane where the
    // ray in front reaches that first (a reversed depth: the plane stops only a ray going away from the camera), and
    // up a level, since the cells about this one are likelier empty too.
    let plane: vec2<f32> = (floor(at) + floor_offset) / cells + nudge;
    var crossing: vec3<f32> = vec3<f32>(plane, surface) * inverse - origin * inverse;

    crossing.z = select(RAY_FAR, crossing.z, direction.z < 0.0 && is_above);

    let nearest: f32 = min(min(crossing.x, crossing.y), crossing.z);

    was_depth_crossed = bitcast<u32>(nearest) == bitcast<u32>(crossing.z);
    along = max(along, nearest);
    position = origin + along * direction;

    if (was_depth_crossed) {
      // Onto the depth plane: at the finest level that is the surface itself, met where the ray crossed into it.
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

// The gloss past which a surface its texture's material marks a metal rises from a dielectric's reflectance head on
// towards its own colour, and the share of metal in that material it takes to be marked one. X-Ray's data holds no
// metalness, only the material its `hmodel` blends between (the G-buffer's `material.z` read back as a material: 2 to 3
// Phong to Metal, 3 to 4 Metal to Oren-Nayar), authored for that look, so both must agree: glass, screens and polished
// paint under Blinn-Phong never turn metal, a rough wall tagged a fifth metal stays a dielectric.
const METAL_GLOSS: vec2<f32> = vec2<f32>(0.6, 0.9);
const METAL_TAGGED: vec2<f32> = vec2<f32>(0.45, 0.55);

// The variance a G-buffer normal has across a pixel, as a slope's: its differences to the next texel each way,
// scaled by one over pi (an independent take on Kaplanyan's 2016 stable specular highlights, his two sigma squared)
// and held to `GEOMETRIC_MOST` of the lobe's alpha squared, under which the roughness stays traceable, so the lobe
// widens over a bumpy normal map seen at grazing instead of the sky sparkling in each bump as foil, and a wet road's
// reflection blurs rather than goes.
const GEOMETRIC_SCALE: f32 = 0.318;
const GEOMETRIC_MOST: f32 = 0.04;

fn geometric_variance(normals: texture_2d<f32>, texel: vec2<i32>) -> f32 {
  let last: vec2<i32> = vec2<i32>(textureDimensions(normals)) - 1;
  let here: vec3<f32> = octahedral_decode(textureLoad(normals, texel, 0).xy);
  let across: vec3<f32> = octahedral_decode(textureLoad(normals, min(texel + vec2<i32>(1, 0), last), 0).xy) - here;
  let down: vec3<f32> = octahedral_decode(textureLoad(normals, min(texel + vec2<i32>(0, 1), last), 0).xy) - here;

  return min(GEOMETRIC_SCALE * (dot(across, across) + dot(down, down)), GEOMETRIC_MOST);
}

// The metres of surface a pixel covers over which its normal map's bumps are filtered away by the mips, from none to
// all, and the variance that stands in for them at most, a slope's: far and grazing ground keeps the roughness its
// bumps gave it up close, rather than reading as a mirror of the sky as the mipped normals flatten (far wet dirt read
// as snow).
const FOOTPRINT: vec2<f32> = vec2<f32>(0.02, 0.3);
const FOOTPRINT_MOST: f32 = 0.04;

// The variance standing in for the bumps a pixel's mipped normal lost, by the metres of surface it covers: its
// distance over the frame's pixels a radian, stretched by how grazing it is seen.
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

// The variance a surface's lobe widens by beyond its gloss: its normal's across the pixel, and the bumps its mips
// lost, the latter never over a puddle's water, which is flat.
fn surface_variance(normals: texture_2d<f32>, depth: texture_depth_2d, texel: vec2<i32>, puddle: f32) -> f32 {
  return geometric_variance(normals, texel) + footprint_variance(normals, depth, texel) * (1.0 - saturate(puddle));
}

// A surface's roughness for its reflection's lobe: the engine's gloss as `reflection_roughness` reads it, the engine's
// wetness and a puddle's water's written into the gloss by the wet patch, widened by the variance of the ripples the
// patch's filtering folded away (Toksvig), so a far puddle's rings soften its reflection instead of vanishing. The
// variance is a slope's, which adds to the lobe's alpha squared, and what comes back is the roughness that alpha is
// the square of.
fn traced_roughness(gloss: f32, variance: f32) -> f32 {
  let alpha: f32 = lobe_alpha(reflection_roughness(gloss));

  return sqrt(sqrt(alpha * alpha + max(variance, 0.0)));
}

// The share of metal in a texture's material, read back from the material table's slice the G-buffer's `material.z`
// holds (`(material + 0.5) / 4` kept in 5 bits, as `material_slice` packs it): rising over Phong to Metal, falling over
// Metal to Oren-Nayar, none in any other.
fn material_metal(slice: f32) -> f32 {
  let material: f32 = slice * 4.0 - 0.5;

  return select(0.0, material - 2.0, material >= 2.0 && material < 3.0) +
    select(0.0, 4.0 - material, material >= 3.0 && material < 4.0);
}

// How far a surface's gloss and material mark it a metal: its gloss past the metals' where its material (`slice`, the
// G-buffer's `material.z`) is tagged one.
fn metal_share(gloss: f32, slice: f32) -> f32 {
  return smoothstep(METAL_GLOSS.x, METAL_GLOSS.y, gloss) * smoothstep(METAL_TAGGED.x, METAL_TAGGED.y,
    material_metal(slice));
}

// A surface's reflectance head on: a dielectric's, lifted towards its own colour as far as it is a metal
// (`metal_share`), and water's over the share of it a puddle's clear coat covers.
fn reflectance_head_on(albedo: vec3<f32>, gloss: f32, coat: f32, slice: f32) -> vec3<f32> {
  return mix(mix(vec3<f32>(DIELECTRIC_F0), albedo, metal_share(gloss, slice)), vec3<f32>(COAT_F0), saturate(coat));
}

// The engine's lighting models' lobes as GGX's roughness, in their slices' order (Oren-Nayar, Blinn, Phong, metal):
// their Blinn-Phong powers, 16, 24, 128 and 24, gloss-blind, at the lobe of a width alike, `α = √(2 / (n + 2))`,
// the roughness α's root (Walter et al. 2007; Lagarde and de Rousiers 2014).
const ENGINE_LOBE_ROUGHNESS: vec4<f32> = vec4<f32>(0.5774, 0.5266, 0.3522, 0.5266);
// A dielectric's reflectance head on for a gloss of one: the engine's gloss is the specular's intensity, never its
// width, read as Unreal's Specular input reads its own, `0.08 × specular`, the common 0.04 at a gloss of a half.
const GLOSS_REFLECTANCE: f32 = 0.08;

// The roughness of a material's lobe as its slice of the material table names it, between two slices' as the table
// filters between them, the last wrapping to the first as the table's sampler wraps.
fn engine_lobe_roughness(slice: f32) -> f32 {
  let material: f32 = slice * 4.0 - 0.5;
  let below: i32 = i32(floor(material));
  let lower: f32 = ENGINE_LOBE_ROUGHNESS[((below % 4) + 4) % 4];
  let upper: f32 = ENGINE_LOBE_ROUGHNESS[((below + 1) % 4 + 4) % 4];

  return mix(lower, upper, material - floor(material));
}

// The water over a surface, from its texels of the wet surface (`wet`) and the wet reach (`reach`): the share a puddle's
// clear coat covers, the gloss the wetting added in all (the engine's, the wet reach's and a puddle's water's), and the
// share a film of water covers, the coat and that added gloss.
struct WaterFilm {
  coat: f32,
  gained: f32,
  film: f32,
};

fn water_film(wet: vec4<f32>, reach: vec4<f32>) -> WaterFilm {
  return WaterFilm(wet.r, reach.b, saturate(wet.r + reach.b));
}

// A surface's material as every path shading it takes it (the reflections and their guides, combine, the sun and the
// lamps): its roughness and reflectance head on from its G-buffer albedo and gloss (`albedo`), its material (`slice`),
// the water over it (`water`) and the variance its lobe widens by. By the reflections' reading of the gloss as the
// lobe's width, as the authored levels keep it; or, at the anchored levels, as the industry converts a legacy gloss:
// the width the engine's own lobe has (`engine_lobe_roughness`), the dry gloss under the wetting's as the specular's
// intensity (`GLOSS_REFLECTANCE`), and water's smoothness and reflectance as far as its film covers it. As the width,
// the terrain's dry gloss of 0.37 was a roughness of 0.15 and the sun made polished stone and wet sand of it; the
// wetting's gloss read as an intensity reflected up to four times what water does, and a soaked bank grazed the sky
// white. Its specular, direct and reflected, is weighed by `shadowing`: one, but at the anchored levels where the
// reflectance falls under 2%, the least a real material reflects, which stands for the specular's shadowing instead
// (Unreal's `saturate(50 · F0)` over the Fresnel's rise; Karis, "Physically Based Shading on Mobile", 2014), so a
// surface the engine glosses at nought reflects nothing at any angle rather than the sky at every grazing blade.
struct SurfaceMaterial {
  roughness: f32,
  head_on: vec3<f32>,
  shadowing: f32,
};

fn surface_material(albedo: vec4<f32>, slice: f32, water: WaterFilm, variance: f32,
  is_anchored: bool) -> SurfaceMaterial {
  let gloss: f32 = albedo.a;
  let wet_roughness: f32 = traced_roughness(gloss, variance);

  if (!is_anchored) {
    return SurfaceMaterial(wet_roughness, reflectance_head_on(albedo.rgb, gloss, water.coat, slice), 1.0);
  }

  let dry: f32 = saturate(gloss - water.gained);
  let dielectric: vec3<f32> = vec3<f32>(GLOSS_REFLECTANCE * dry);
  let head_on: vec3<f32> = mix(mix(dielectric, albedo.rgb, metal_share(dry, slice)), vec3<f32>(COAT_F0), water.film);

  return SurfaceMaterial(mix(engine_lobe_roughness(slice), wet_roughness, water.film), head_on,
    saturate(50.0 * max(head_on.r, max(head_on.g, head_on.b))));
}

// A surface as the one BRDF (`common/brdf`) shades it: its material (`surface_material`) and its lobe's directional
// albedo for white at the cosine of the view to its normal (`facing`), from the split-sum table.
struct BrdfSurface {
  roughness: f32,
  head_on: vec3<f32>,
  shadowing: f32,
  white: f32,
};

fn brdf_surface(table: texture_2d<f32>, material: SurfaceMaterial, facing: f32) -> BrdfSurface {
  let split: vec2<f32> = brdf_table_split(table, material.roughness, saturate(facing));

  return BrdfSurface(material.roughness, material.head_on, material.shadowing, split.x + split.y);
}

// The sun's angular radius, which its glint's lobe is widened by, so a mirror shows the disc rather than a point; and
// the most of the sun's light, by its luminance, a glint sends the eye, a fifth of the half float's range, so a
// mirror's peak blooms rather than overflowing the frame's light.
const SUN_ANGULAR_RADIUS: f32 = 0.00465;
const SUN_GLINT_MOST: f32 = 4096.0;

// The share of the sun's light a surface reflects to the eye: GGX's lobe over its reflectance head on and roughness,
// widened by the sun's disc, Smith's height-correlated visibility and Schlick's Fresnel, by the cosine the sun lights
// it at. `normal`, `to_eye` and `to_sun` share a space.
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

// How much of the sky a surface's reflection sees past what stands about it, from how much of the hemisphere lights the
// surface (its baked and its screen occlusion together) at its roughness and facing: Lagarde and de Rousiers', a rough
// surface's wide lobe occluded as its hemisphere is, a mirror's only where the view grazes.
fn specular_occlusion(facing: f32, occlusion: f32, roughness: f32) -> f32 {
  return saturate(pow(saturate(facing) + occlusion, exp2(-16.0 * roughness - 1.0)) - 1.0 + occlusion);
}

// Times a reflection re-aims through the reflection probe's depth; and the metres past which a texel of it is as far
// as the sky, re-aimed by nothing.
const PARALLAX_STEPS: u32 = 3u;
const PARALLAX_FAR: f32 = 1000.0;

// The direction a reflection reads the reflection probe along: not its own from the camera, which pasted every
// surrounding tree at infinity, so a puddle's tree swung across it as the camera moved, but from the cube's centre
// through the point the ray would meet. `origin` is the reflecting point's offset from the camera
// in renderer space, `direction` the ray's; the cube's first mip holds each texel's metres from the camera (none for
// the sky), and the point is found by a few re-aims: the ray's length to the depth read along the last aim, projected
// onto the ray. Over the sky, or where the cube holds no depth, the direction is the ray's own.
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

// The sky a reflection reads where it meets nothing, along a renderer-space direction at a roughness: the prefiltered
// cube at the mip the roughness names, its last mip at roughness one whatever its size.
fn prefiltered_sky(cube: texture_cube<f32>, cube_sampler: sampler, direction: vec3<f32>, roughness: f32) -> vec3<f32> {
  let last: f32 = f32(textureNumLevels(cube) - 1u);

  return textureSampleLevel(cube, cube_sampler, direction, saturate(roughness) * last).rgb;
}

// A surface's roughness for its reflection's lobe, from the engine's gloss: X-Ray's terrain runs from none on bare
// ground to about 0.37 on asphalt (roughness 0.15); the wet film's 0.43 is a roughness of 0.12, a puddle's water's
// 0.74 one of 0.02.
fn reflection_roughness(gloss: f32) -> f32 {
  let rough: f32 = 1.0 - sqrt(saturate(gloss));

  return rough * rough;
}

// The weights a colour's luminance is taken by.
const LUMINANCE: vec3<f32> = vec3<f32>(0.299, 0.587, 0.114);
// The luminance what a ray meets is held to, so a lamp's glass or a sunlit highlight does not flare what reflects it.
const RADIANCE_LIMIT: f32 = 6.0;

// A colour's luminance as the reflections weigh and hold what they trace: by Rec. 601's weights, never quite none,
// apart from `common/luminance`'s.
fn traced_luminance(colour: vec3<f32>) -> f32 {
  return max(dot(colour, LUMINANCE), 0.001);
}

// Fog along a path of `length` metres between two points seen under the frame's lighting `state`, none of the camera's
// own offset: what a reflection gathers on its way from what it reflects to the surface, which combine then fogs from
// the camera as it fogs the surface.
fn path_fog(state: Lighting, length: f32) -> f32 {
  return saturate(length * state.fog.y) * state.fog_color.w;
}

// Requests a workgroup of the reflections' scene pass traces, which a pass listing them counts its dispatch by; and the
// workgroups a row of that dispatch holds, the most one dimension may.
const TRACE_REQUEST_WORKGROUP: u32 = 64u;
const TRACE_REQUEST_ROW: u32 = 65535u;
// The head's word holding the wait a list's pixels stretch their turns by; the share of the list's room the rays its
// pixels ask are kept to by it; and the most it stretches them.
const TRACE_REQUEST_WAIT: u32 = 4u;
const TRACE_REQUEST_FILL: f32 = 0.85;
const TRACE_REQUEST_WAIT_MOST: u32 = 16u;

// Set in a request's `hit_end` for the water's reflection: its hit written tonemapped, as the scene the water reads
// was, its length the hit's distance along the view, and no reason, the water keeping no ends.
const TRACE_REQUEST_WATER: u32 = 0x80000000u;
// From this bit of a surface's request's `hit_end` up, the corners of its pixel's quad that take its answer under the
// reflections' ray budgets, one bit a corner; below it, the reason its ends take.
const TRACE_REQUEST_MATES_SHIFT: u32 = 8u;
const TRACE_REQUEST_REASON: u32 = 0xffu;

// Where a request's ray starts, as it carries it in three floats, so a request needs no vector's alignment.
fn trace_request_origin(origin: array<f32, 3>) -> vec3<f32> {
  return vec3<f32>(origin[0], origin[1], origin[2]);
}

fn pack_trace_request_origin(origin: vec3<f32>) -> array<f32, 3> {
  return array<f32, 3>(origin.x, origin.y, origin.z);
}

// The sky's share a water's request carries in its reason's low half (a half float), which the water's sky is lit by
// where its ray meets nothing.
fn trace_request_sky_share(hit_end: u32) -> f32 {
  return unpack2x16float(hit_end & 0xffffu).x;
}
