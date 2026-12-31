#import "common/sky_box"
#import "common/fog_colour"
#import "common/scene_light"
#import "common/display_transform"
#import "common/water_surface"
#import "generated/static/water"

// Draws water as the vanilla engine's `water.vs`, `water.ps` and `waterd.ps` do, with the extended engine's programs
// over them.
//
// A wave lifts the surface, and two scrolling normal layers bend the sky's reflection, which the fresnel mixes with the
// base by the base's alpha. Light is per vertex: the hemisphere, the sun and the ambient. Soft water fades by the depth
// behind it, darkens with it towards `water_intensity`, has foam in the shallows and is fogged. The colour is drawn
// over the lit frame as it shows, since `water.ps` writes without the tonemap; the distortion goes to its own target.

@vertex
fn vs_water(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32) -> WaterVarying {
  return water_vertex(vertex_index, instance_index, water);
}

// Returns both keyframes' skies along a world direction, without the sky's rotation, which turns only the sky box.
fn sky_cubes(direction: vec3<f32>) -> vec3<f32> {
  let lookup: vec3<f32> = cube_lookup(direction);

  return mix(
    textureSampleLevel(sky_cube_0, sky_clamp, lookup, 0.0).rgb,
    textureSampleLevel(sky_cube_1, sky_clamp, lookup, 0.0).rgb,
    lighting.sky.w,
  );
}

// Rate per metre at which the flat colour hides a deepening bottom, and the share of the colour that is left over the
// dark of the deep: those of the engine's soft water seen from straight above.
const FLAT_COLOR_DENSITY: f32 = 4.0;
const FLAT_COLOR_SHARE: f32 = 0.75;

// Index of the instance count in an indirect draw's words (`WaterIndirectArgs`).
const DRAW_INSTANCES: u32 = 1u;

// Writes the refractive water's nearest depth, as the depth-only pipeline does, and marks that some water shows by
// giving `water_drawn`'s full-screen draw its instance. The copy of the frame and the reflection's blur draw by it in
// the same frame.
//
// Writing storage delays the depth test until after the fragment shades, so the scene's depth is tested here first. The
// target is the scene's depth with only water over it, so both tests agree. The word is read before it is written, so a
// core writes it about once a frame.
@fragment
fn fs_water_depth_drawn(in: WaterVarying) {
  if (in.clip.z > textureLoad(depth_target, vec2<i32>(in.clip.xy), 0) && water_drawn[DRAW_INSTANCES] == 0u) {
    water_drawn[DRAW_INSTANCES] = 1u;
  }
}

@fragment
fn fs_water(in: WaterVarying) -> WaterOutput {
  let fragment: WaterFragment = read_water(in, water, lighting, depth_target, nearest_water);
  let flags: u32 = fragment.flags;
  let base: vec4<f32> = fragment.base;
  let reflected: vec3<f32> = fragment.reflected;
  let to_point: vec3<f32> = fragment.to_point;
  let light: vec3<f32> = fragment.light;
  var lit: vec3<f32>;
  var plain_alpha: f32;

  if ((flags & SURFACE_IS_EXTENDED_WATER) != 0u) {
    // The extended engine's `water.ps`: the whole sky mixed with the base by its alpha, then the sun's highlight, by
    // the switches its program defines. The fresnel uses the reflection before the sky's remapping.
    let power: f32 = pow(saturate(dot(reflected, to_point)), 9.0);
    let sky: vec3<f32> = sky_cubes(vec3<f32>(reflected.x, reflected.y * 2.0 - 1.0, reflected.z)) * water.reflection;
    let albedo: vec3<f32> = select(base.rgb, base.rgb * light, (flags & SURFACE_IS_TRANSPARENT) != 0u);
    var color: vec3<f32> = select(albedo, mix(sky, albedo, base.a), (flags & SURFACE_IS_REFLECTING) != 0u);

    if ((flags & SURFACE_IS_SPECULAR) != 0u) {
      // `specular_phong(v2point, Nw, L_sun_dir_w) * 4`.
      let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
      let sun: vec3<f32> = -(rotation * lighting.to_sun.xyz);

      color += sun_shown(lighting) * pow(abs(dot(normalize(to_point + sun), fragment.surface_normal)), 256.0) * 4.0;
    }

    lit = color * light * 2.0;
    plain_alpha = 0.55 + power * 0.25;
  } else {
    // The vanilla engine's `water.ps`: the sky squared and doubled, weighed by the fresnel and mixed with the base by
    // its alpha.
    let power: f32 = pow(saturate(dot(fragment.remapped, to_point)), 9.0);
    let sky: vec3<f32> = sky_cubes(fragment.remapped);
    let amount: f32 = (0.15 + power * 0.25) * water.reflection;

    lit = mix(sky * sky * 2.0 * amount, base.rgb, base.a) * light * 2.0;
    plain_alpha = 0.75 + power * 0.25;
  }

  // `NEED_SOFT_WATER` and `USE_SOFT_WATER`: the depth behind the surface fades, darkens and foams it.
  let depth: f32 = fragment.depth;
  let deepened: vec3<f32> = mix(vec3<f32>(water.intensity * 0.1), lit, plain_alpha);
  let faded: f32 = max(1.0 - exp(depth * -4.0), min(plain_alpha, saturate(depth)));
  let shallow: f32 = saturate(-depth * dot(fragment.normal, to_point));
  let is_foamed: bool = (flags & SURFACE_IS_EXTENDED_WATER) == 0u || (flags & SURFACE_IS_FOAMED) != 0u;
  let foamed: f32 = smoothstep(0.025, 0.05, shallow) * (1.0 - smoothstep(0.075, 0.1, shallow)) * fragment.foam.a *
    camera.switches.x * f32(is_foamed);
  let soft_color: vec3<f32> = mix(mix(deepened, fragment.foam.rgb * water.intensity, foamed), lit, 1.0 - water.soft);
  let soft_alpha: f32 = mix(mix(faded, fragment.foam.a, foamed), plain_alpha, 1.0 - water.soft);
  let is_soft: bool = (flags & SURFACE_IS_SOFT_WATER) != 0u;
  let color: vec3<f32> = select(lit, soft_color, is_soft);
  let seen: f32 = 1.0 - fragment.fog;
  // Plain `water` is opaque, `blend(false)`; soft water's alpha is also faded by the fog twice.
  let alpha: f32 = select(1.0, soft_alpha * seen * seen, is_soft);
  let finished: vec3<f32> =
    mix(color, fog_shown_toward(lighting, normalize(in.world - camera.position.xyz)), fragment.fog);
  var out: WaterOutput;

  // A picture painted for the engine's display, which enters the scene through the frame's display.
  out.color = vec4<f32>(
    scene_from_shown(picture_for_display(select(base.rgb, finished, lighting.params.y > 0.5), lighting.display)),
    alpha,
  );
  out.distortion = write_distortion(fragment, water);
  out.motion = camera_motion(in.world, in.previous);

  return out;
}

// Draws water as a map shows it: the average colour of its base texture, whose repeats would tile a lake seen from
// above, in the light of the engine's water, over a bottom that shows only at the shore. The average is the texture's
// coarsest mip, so a texture without mips gives the colour of its middle instead.
@fragment
fn fs_water_flat_color(in: WaterVarying) -> WaterOutput {
  let fragment: WaterFragment = read_water(in, water, lighting, depth_target, nearest_water);
  let slot: u32 = surfaces[in.surface].textures[SLOT_BASE];
  let coarsest: f32 = f32(textureNumLevels(textures[slot]) - 1u);
  let average: vec3<f32> = textureSampleLevel(textures[slot], texture_sampler, vec2<f32>(0.5), coarsest).rgb;
  let base: vec3<f32> = mix(fragment.base.rgb, average, camera.switches.x);
  let lit: vec3<f32> = mix(vec3<f32>(water.intensity * 0.1), base * fragment.light * 2.0, FLAT_COLOR_SHARE);
  let seen: f32 = 1.0 - fragment.fog;
  let finished: vec3<f32> = mix(
    lit,
    fog_shown_toward(lighting, normalize(in.world - camera.position.xyz)),
    fragment.fog,
  );
  var out: WaterOutput;

  out.color = vec4<f32>(
    scene_from_shown(picture_for_display(select(base, finished, lighting.params.y > 0.5), lighting.display)),
    (1.0 - exp(-FLAT_COLOR_DENSITY * max(fragment.depth, 0.0))) * seen * seen,
  );
  // Blended in at zero, so what lies behind is not distorted.
  out.distortion = vec4<f32>(0.0);
  out.motion = camera_motion(in.world, in.previous);

  return out;
}
