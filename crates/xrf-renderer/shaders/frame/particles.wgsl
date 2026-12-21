enable wgpu_binding_array;

#import "common/camera"
#import "common/scene_light"
#import "common/lighting"
#import "common/display_transform"
#import "common/hmodel"
#import "common/sun_shadow"
#import "common/quad"

// The particle sprites `CParticleEffect::Render` draws forward over the finished scene: each quad's corners as the
// engine fills them, coloured by the particle and textured by its effect, faded where they meet the scene behind them
// (`USE_SOFT_PARTICLES`) and, on the extended engine, into the fog. Unlit as the engine draws them: `particle.ps` is
// the vertex colour times the texture. Under linear lighting a sprite that covers what is behind it
// (`ParticleBlend::is_covering`) is matter, lit by the light that falls on it; an added one is light and shows as
// painted. A distorting effect's quads draw again into the distortion target, as `particle_distort.ps` writes them.

// The quads' corners as the engine fills them, the effects' surfaces, the frame's lighting and exposure, the sun's
// shadow and the scene's depth.
#import "generated/frame/particles"

@group(2) @binding(0) var textures: binding_array<texture_2d<f32>>;
@group(2) @binding(1) var texture_sampler: sampler;

const SURFACE_IS_CLAMPED: u32 = 1u;

// A corner's flag: its quad is drawn through the first-person lens, as its emitter's first-person object is.
const CORNER_IS_FIRST_PERSON: u32 = 1u;

// `DEPTH_EPSILON`: metres a particle stands in front of the scene before it is faded at all.
const DEPTH_EPSILON: f32 = 0.1;

// What the depth behind a particle reads where nothing was drawn: `100000`, as the sky writes no position.
const FAR_BEHIND: f32 = 100000.0;

// The least alpha drawn, `clip(result.a - 0.01 / 255)`.
const LEAST_ALPHA: f32 = 0.01 / 255.0;

struct ParticleVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) color: vec4<f32>,
  @location(2) view_position: vec3<f32>,
  @location(3) @interpolate(flat) surface: u32,
  // The light on a covering sprite at its corner (`vs_particle_covering`); nothing for any other, or under the engine's
  // light, which lights no sprite.
  @location(4) light: vec3<f32>,
  // Its corner's flags, which its whole quad shares.
  @location(5) @interpolate(flat) flags: u32,
};

// The corner of its quad a vertex draws.
fn particle_corner(index: u32) -> ParticleVertex {
  return vertices[index / 6u * 4u + QUAD_INDICES[index % 6u]];
}

// A quad's corner as the engine fills it, under the `light` on it. A first-person one stands truly in the world and is
// shown where the first-person lens sees it, at the first-person objects' depth; a view drawing none collapses it.
fn corner_varying(corner: ParticleVertex, light: vec3<f32>) -> ParticleVarying {
  let is_first_person: bool = (corner.flags & CORNER_IS_FIRST_PERSON) != 0u;
  var world: vec4<f32> = vec4<f32>(corner.position, 1.0);
  var out: ParticleVarying;

  if (is_first_person) {
    world = vec4<f32>(camera_first_person_world((camera.view * world).xyz, camera.view), 1.0);
  }

  out.clip = camera.view_projection * world;

  if (is_first_person) {
    out.clip = camera_first_person_clip(out.clip);
  }

  out.uv = corner.uv;
  out.color = unpack4x8unorm(corner.color);
  out.view_position = (camera.view * world).xyz;
  out.surface = corner.surface;
  out.light = light;
  out.flags = corner.flags;

  return out;
}

@vertex
fn vs_particle(@builtin(vertex_index) index: u32) -> ParticleVarying {
  return corner_varying(particle_corner(index), vec3<f32>(0.0));
}

// A covering sprite's corner with the light on it under linear lighting: a puff has no facing, so the light matter in
// the air takes, the sun's as its shadow stands at the corner.
@vertex
fn vs_particle_covering(@builtin(vertex_index) index: u32) -> ParticleVarying {
  let corner: ParticleVertex = particle_corner(index);
  var light: vec3<f32> = vec3<f32>(0.0);

  if (is_light_linear()) {
    light = unfacing_light(lighting, sun_shadow_tap(sun_maps_cascades, shadows, corner.position));
  }

  return corner_varying(corner, light);
}

// `Contrast`: a piecewise curve steepening the middle of a fade.
fn contrast(input: f32, power: f32) -> f32 {
  let is_above_half: bool = input > 0.5;
  let raised: f32 = 0.5 * pow(saturate(2.0 * select(input, 1.0 - input, is_above_half)), power);

  return select(raised, 1.0 - raised, is_above_half);
}

// A texture of the surface's at the varying's coordinate, clamped or wrapped as the surface says.
fn sample_surface(surface: ParticleSurface, texture: u32, uv: vec2<f32>) -> vec4<f32> {
  // Taken before the branch: the texture's index and its sampler vary across the frame.
  let dx: vec2<f32> = dpdx(uv);
  let dy: vec2<f32> = dpdy(uv);

  if ((surface.flags & SURFACE_IS_CLAMPED) != 0u) {
    return textureSampleGrad(textures[texture], clamped_sampler, uv, dx, dy);
  }

  return textureSampleGrad(textures[texture], texture_sampler, uv, dx, dy);
}

// The extended engine's `particle.ps` and `particle_distort.ps` fade their alpha by what of the fog is left, squared;
// the vanilla engine fogs no particle.
fn fogged(alpha: f32, view_position: vec3<f32>) -> f32 {
  if (lighting.engine.x > 0.5) {
    let left: f32 = 1.0 - fog_amount(lighting, view_position);

    return alpha * left * left;
  }

  return alpha;
}

// A sprite's colour as painted, taken into the light the scene holds: a picture painted for the engine's display, so it
// enters as the frame's display shows it as the engine's curve does (`picture_for_display`), as the sky does.
fn as_painted(drawn: vec4<f32>) -> vec4<f32> {
  return vec4<f32>(scene_from_shown(picture_for_display(drawn.rgb, lighting.display)), drawn.a);
}

// An added sprite, light of its own: its colour as painted.
@fragment
fn fs_particle(in: ParticleVarying) -> @location(0) vec4<f32> {
  return as_painted(particle_texel(in));
}

// A sprite covering the scene behind it: under linear lighting its colour is its albedo, times the light on it, shown
// at the frame's exposure as a lit surface is; under the engine's the picture `fs_particle` draws.
@fragment
fn fs_particle_covering(in: ParticleVarying) -> @location(0) vec4<f32> {
  let drawn: vec4<f32> = particle_texel(in);

  if (!is_light_linear()) {
    return as_painted(drawn);
  }

  return vec4<f32>(scene_from_light(authored_colour(drawn.rgb) * in.light, frame_scale(lighting, exposure)), drawn.a);
}

// A multiplied sprite's texel, a factor the scene is multiplied by rather than a colour, so left as it is.
@fragment
fn fs_particle_multiplied(in: ParticleVarying) -> @location(0) vec4<f32> {
  return particle_texel(in);
}

// The sprite's texel as the engine draws it: tinted, soft against the scene behind it, cut at its reference and faded
// by the fog.
fn particle_texel(in: ParticleVarying) -> vec4<f32> {
  let surface: ParticleSurface = surfaces[in.surface];
  var result: vec4<f32> = in.color * sample_surface(surface, surface.texture, in.uv);

  // `USE_SOFT_PARTICLES`: faded by how far the scene behind stands past it.
  let stored: f32 = textureLoad(depth_target, vec2<i32>(in.clip.xy), 0);
  var behind: f32 = -camera_view_position(in.clip.xy, stored).z;

  if ((in.flags & CORNER_IS_FIRST_PERSON) != 0u) {
    behind = camera_first_person_distance(stored);
  }

  var space: f32 = behind + in.view_position.z - DEPTH_EPSILON;

  if (stored <= 0.0 || space < -2.0 * DEPTH_EPSILON) {
    space = FAR_BEHIND;
  }

  let fade: f32 = contrast(saturate(space * 1.3), 2.0);

  result = result * fade;

  if (result.a <= max(LEAST_ALPHA, surface.alpha_reference)) {
    discard;
  }

  result.a = fogged(result.a, in.view_position);

  return result;
}

// `particle_distort.ps`: the distortion map's colour, blended in by its alpha times the particle's mean colour; neither
// soft nor tested.
@fragment
fn fs_distort(in: ParticleVarying) -> @location(0) vec4<f32> {
  let surface: ParticleSurface = surfaces[in.surface];
  let distort: vec4<f32> = sample_surface(surface, surface.distortion, in.uv);
  let factor: f32 = distort.a * dot(in.color.rgb, vec3<f32>(0.33));

  return vec4<f32>(distort.rgb, fogged(factor, in.view_position));
}
