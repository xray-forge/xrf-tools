enable wgpu_binding_array;

#import "common/camera"
#import "common/scene_light"
#import "common/lighting"
#import "common/display_transform"
#import "common/hmodel"
#import "common/luminance"
#import "common/sun_shadow"
#import "common/quad"

// Particle sprites of `CParticleEffect::Render`, drawn forward into a layer of display values over the finished scene
// (`frame/display_blend`), so they blend as the engine blends them, a sprite's alpha being its cover. Each sprite is
// coloured by its particle, textured by its effect, faded near the scene behind it (`USE_SOFT_PARTICLES`) and, on the
// extended engine, faded by the fog. `particle.ps` is unlit: the vertex colour times the texture.
//
// Under linear lighting a sprite that covers the scene (`ParticleBlend::is_covering`) is lit as matter, while an
// additive one is light and shows as painted. Quads of a distorting effect draw again into the distortion target, as in
// `particle_distort.ps`.

// Quad corners as the engine fills them, the effects' surfaces, the lighting and exposure, the sun's shadow and the
// scene's depth.
#import "generated/frame/particles"

@group(2) @binding(0) var textures: binding_array<texture_2d<f32>>;
@group(2) @binding(1) var texture_sampler: sampler;

const SURFACE_IS_CLAMPED: u32 = 1u;

// Corner flag: the quad is drawn through the first-person lens, like its emitter.
const CORNER_IS_FIRST_PERSON: u32 = 1u;

// `DEPTH_EPSILON`: metres in front of the scene at which a particle has faded out.
const DEPTH_EPSILON: f32 = 0.1;

// Distance to the scene where nothing is drawn: `100000`, as the sky writes no position.
const FAR_BEHIND: f32 = 100000.0;

// Least alpha that is drawn, `clip(result.a - 0.01 / 255)`.
const LEAST_ALPHA: f32 = 0.01 / 255.0;

struct ParticleVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  @location(1) color: vec4<f32>,
  @location(2) view_position: vec3<f32>,
  @location(3) @interpolate(flat) surface: u32,
  // Light on a covering sprite at its corner (`vs_particle_covering`); zero for other sprites and under the engine's
  // light.
  @location(4) light: vec3<f32>,
  // Corner flags, the same over the whole quad.
  @location(5) @interpolate(flat) flags: u32,
};

// Returns the quad corner of a vertex.
fn particle_corner(index: u32) -> ParticleVertex {
  return vertices[index / 6u * 4u + QUAD_INDICES[index % 6u]];
}

// Builds a corner's varyings with the `light` on it. A first-person corner has its true world position and is projected
// through the first-person lens at first-person depth; a view that draws none collapses it.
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

// Emits a corner of a covering sprite, lit under linear lighting. A puff has no facing, so it takes the light of matter
// in the air, with the sun's shadow at the corner.
@vertex
fn vs_particle_covering(@builtin(vertex_index) index: u32) -> ParticleVarying {
  let corner: ParticleVertex = particle_corner(index);
  var light: vec3<f32> = vec3<f32>(0.0);

  if (is_light_linear()) {
    light = unfacing_light(lighting, sun_shadow_tap(sun_maps_cascades, shadows, corner.position));
  }

  return corner_varying(corner, light);
}

// `Contrast`: applies a piecewise curve that steepens the middle of a fade.
fn contrast(input: f32, power: f32) -> f32 {
  let is_above_half: bool = input > 0.5;
  let raised: f32 = 0.5 * pow(saturate(2.0 * select(input, 1.0 - input, is_above_half)), power);

  return select(raised, 1.0 - raised, is_above_half);
}

// Samples a texture of the surface, clamped or wrapped by the surface's flag.
fn sample_surface(surface: ParticleSurface, texture: u32, uv: vec2<f32>) -> vec4<f32> {
  // Derivatives are taken before the branch, since the texture index and the sampler are not uniform.
  let dx: vec2<f32> = dpdx(uv);
  let dy: vec2<f32> = dpdy(uv);

  if ((surface.flags & SURFACE_IS_CLAMPED) != 0u) {
    return textureSampleGrad(textures[texture], clamped_sampler, uv, dx, dy);
  }

  return textureSampleGrad(textures[texture], texture_sampler, uv, dx, dy);
}

// Fades alpha by the square of the light the fog lets through, as the extended engine's `particle.ps` and
// `particle_distort.ps` do; the vanilla engine does not fog particles.
fn fogged(alpha: f32, view_position: vec3<f32>) -> f32 {
  if (lighting.engine.x > 0.5) {
    let left: f32 = 1.0 - fog_amount(lighting, view_position);

    return alpha * left * left;
  }

  return alpha;
}

// Returns a sprite's colour, painted for the engine's display, as the frame shows it, like the sky
// (`picture_for_display`).
fn as_painted(drawn: vec4<f32>) -> vec4<f32> {
  return vec4<f32>(picture_for_display(drawn.rgb, lighting.display), drawn.a);
}

// Draws an additive sprite, which is light, in its painted colour.
@fragment
fn fs_particle(in: ParticleVarying) -> @location(0) vec4<f32> {
  return as_painted(particle_texel(in));
}

// Returns a covering sprite's colour and alpha: under linear lighting its colour is an albedo, lit and exposed like a
// surface; under the engine's light it shows as painted.
fn covering_texel(in: ParticleVarying) -> vec4<f32> {
  let drawn: vec4<f32> = particle_texel(in);

  if (!is_light_linear()) {
    return as_painted(drawn);
  }

  return vec4<f32>(shown_from_light(authored_colour(drawn.rgb) * in.light, frame_scale(lighting, exposure)), drawn.a);
}

// Draws a sprite that covers the scene by its alpha.
@fragment
fn fs_particle_covering(in: ParticleVarying) -> @location(0) vec4<f32> {
  return covering_texel(in);
}

// Draws a sprite that replaces the scene whole, whatever its alpha.
@fragment
fn fs_particle_opaque(in: ParticleVarying) -> @location(0) vec4<f32> {
  return vec4<f32>(covering_texel(in).rgb, 1.0);
}

// Draws a multiplied sprite, whose texel is a factor on what the scene shows, not a colour.
@fragment
fn fs_particle_multiplied(in: ParticleVarying) -> @location(0) vec4<f32> {
  return as_factor(particle_texel(in).rgb, 1.0);
}

// Draws a multiplied sprite whose texel counts twice.
@fragment
fn fs_particle_multiplied_doubled(in: ParticleVarying) -> @location(0) vec4<f32> {
  return as_factor(particle_texel(in).rgb, 2.0);
}

// Returns a factor that counts `times` over with the cover it stands for: the luminance it takes away. A layer has one
// cover for all channels, so a coloured factor tints what is in the layer and darkens the scene behind evenly.
fn as_factor(texel: vec3<f32>, times: f32) -> vec4<f32> {
  return vec4<f32>(texel, 1.0 - luminance(texel) * times);
}

// Returns the sprite's texel as the engine draws it: tinted, faded near the scene, alpha tested and fogged.
fn particle_texel(in: ParticleVarying) -> vec4<f32> {
  let surface: ParticleSurface = surfaces[in.surface];
  var result: vec4<f32> = in.color * sample_surface(surface, surface.texture, in.uv);

  // `USE_SOFT_PARTICLES`: fades the sprite by its distance in front of the scene.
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

// `particle_distort.ps`: writes the distortion map, blended by its alpha times the particle's mean colour, with no soft
// fade or alpha test.
@fragment
fn fs_distort(in: ParticleVarying) -> @location(0) vec4<f32> {
  let surface: ParticleSurface = surfaces[in.surface];
  let distort: vec4<f32> = sample_surface(surface, surface.distortion, in.uv);
  let factor: f32 = distort.a * dot(in.color.rgb, vec3<f32>(0.33));

  return vec4<f32>(distort.rgb, fogged(factor, in.view_position));
}
