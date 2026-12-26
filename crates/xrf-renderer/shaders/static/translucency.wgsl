enable dual_source_blending;

#import "static/gbuffer"
#import "common/scene_light"
#import "common/display_transform"
#import "common/hmodel"
#import "common/fog_colour"
#import "common/sky_box"
#import "common/sun_shadow"

// Composites static translucent surfaces over the lit frame, as the engine's forward passes do after the deferred ones.
//
// Blended level surfaces are lit as `lmapE` or `vert` does, spawned models per vertex as `model_def_lq` or
// `model_env_lq` does, both into the frame already tonemapped. Added and multiplied surfaces are drawn as their texture
// reads and fade in the fog by leaving what is behind them. Wall marks are laid into the G-buffer's albedo before any
// light.
//
// Every blend is one equation, the surface's colour plus what is behind it times a second colour, so one pipeline a
// target draws them all. The game's blends are painted for display values, so a linear scene takes the light and the
// factor that show the same, found from a copy of the scene before these surfaces.

#import "generated/static/translucency"
// Sky bind group, of which both skies, the irradiance cubes and their sampler are read.
@group(4) @binding(0) var sky_cube_0: texture_cube<f32>;
@group(4) @binding(1) var sky_cube_1: texture_cube<f32>;
@group(4) @binding(2) var sky_environment_0: texture_cube<f32>;
@group(4) @binding(3) var sky_environment_1: texture_cube<f32>;
@group(4) @binding(6) var sky_clamp: sampler;
// Cubes that environment-mapped models mix towards, `s_env`, by the slot a surface names; slot 0 means none.
@group(4) @binding(8) var environments: binding_array<texture_cube<f32>, 16>;

struct TranslucencyOutput {
  // Colour the surface adds.
  @location(0) @blend_src(0) color: vec4<f32>,
  // Factor on what is behind the surface.
  @location(0) @blend_src(1) behind: vec4<f32>,
};

// Lights a blended surface as the deferred frame does, with the sun weighed by the lightmap's own term, then fogs and
// tonemaps it as `combine_2` does.
fn lit_color(shaded: GBufferOutput, position: vec3<f32>, fog: f32) -> vec3<f32> {
  let normal: vec3<f32> = octahedral_decode(shaded.normal);
  let slice: f32 = shaded.material.z;
  let light: vec4<f32> = sun_light(lighting, material_lut, lut_sampler, normal, camera_view_ray(position), slice) * shaded.material.y;
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
  let occlusion: f32 = mix(1.0, shaded.material.x, camera.switches.z);
  let albedo: vec4<f32> = vec4<f32>(authored_colour(shaded.albedo.rgb), shaded.albedo.a);
  let color: vec3<f32> = hmodel(lighting, material_lut, lut_sampler, sky_environment_0, sky_environment_1, sky_clamp,
    albedo, light, normalize(rotation * normal), normalize(rotation * camera_view_ray(position)), slice, occlusion,
    vec3<f32>(1.0));

  return shown_from_light(fog_mixed(lighting, color, fog_light(lighting, normalize(rotation * position)), fog),
    frame_scale(lighting, exposure));
}

// Lights a spawned model per vertex, as the engine's forward model passes do: its object's sky share over the up-facing
// hemisphere, the ambient, and the sun where it reaches. The engine casts one ray an object towards the sun; this reads
// the cascades at the vertex.
@vertex
fn vs_model_lit(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32)
  -> GBufferVarying {
  let pulled: PulledVertex = pull(vertex_index, instance_index);
  var out: GBufferVarying = model_vertex(pulled);
  let world: vec3<f32> = out.world;
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
  let normal_world: vec3<f32> = normalize(rotation * out.normal);
  let facing: f32 = dot(out.normal, lighting.to_sun.xyz);
  let sun: f32 = sun_shadow(sun_maps_cascades, shadow_compare, shadows, world,
    normal_world, facing, normal_world);

  out.light = out.sky * max(0.0, normal_world.y) * lighting.forward_hemi.rgb + lighting.forward_ambient.rgb
    + sun * lighting.forward_sun.rgb * saturate(facing);

  return out;
}

// Lights a level surface's vertex as `vert.vs` does: its baked colour, the hemisphere by its occlusion, the sun by its
// share, and the ambient. A lightmapped surface is lit in the fragment instead.
@vertex
fn vs_baked_lit(@builtin(vertex_index) vertex_index: u32, @builtin(instance_index) instance_index: u32)
  -> GBufferVarying {
  let pulled: PulledVertex = pull(vertex_index, instance_index);
  var out: GBufferVarying = baked_vertex(pulled, vertex_index);

  if ((surfaces[pulled.surface].flags & SURFACE_HAS_LIGHTMAP) == 0u) {
    let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
    let normal_world: vec3<f32> = normalize(rotation * out.normal);
    // `D3DCOLOR`: blue, green, red, then the sun's share.
    let color: vec4<f32> = unpack4x8unorm(words[pulled.word + VERTEX_EXTRA]);
    let hemi: f32 = unpack4x8unorm(words[pulled.word + VERTEX_NORMAL]).w;

    out.light = color.zyx + forward_hemi(normal_world) * hemi + forward_sun(normal_world) * color.w +
      lighting.forward_ambient.rgb;
  }

  return out;
}

// `v_hemi`: returns the hemisphere's colour by how far a world normal faces up.
fn forward_hemi(normal_world: vec3<f32>) -> vec3<f32> {
  return lighting.forward_hemi.rgb * (0.5 + 0.5 * normal_world.y);
}

// `v_sun`: returns the sun's colour by how far a world normal faces it, clamped at 0 as the forward models' is. The
// engine does not clamp it, which cancels the hemisphere and the ambient on a pane facing away from the sun.
fn forward_sun(normal_world: vec3<f32>) -> vec3<f32> {
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));

  return lighting.forward_sun.rgb * saturate(dot(normal_world, normalize(rotation * lighting.to_sun.xyz)));
}

// Returns the sky cubes' colour along a reflected world direction, blended between the two keyframes.
fn sky_reflection(reflected: vec3<f32>) -> vec3<f32> {
  let lookup: vec3<f32> = cube_lookup(reflected);

  return mix(textureSampleLevel(sky_cube_0, sky_clamp, lookup, 0.0).rgb,
    textureSampleLevel(sky_cube_1, sky_clamp, lookup, 0.0).rgb, lighting.sky.w);
}

// Draws a blended level surface as the engine's forward pass does, into the frame already tonemapped.
//
// `lmapE` uses its lightmap's colour, the sun by the lightmap's share and the hemisphere by its hemisphere lightmap,
// with the base mixed towards the reflected sky where its alpha is thin. `vert` uses the light of its vertices. Both
// are doubled and fogged, their alpha fades by the fog's square, and texels at or below the alpha reference, 0 for
// most, are discarded.
fn level_translucent(in: GBufferVarying, surface: Surface, base: vec4<f32>) -> TranslucencyOutput {
  if (base.a <= surface.alpha_reference) {
    discard;
  }

  let texel: vec3<f32> = mix(untextured_color(surface.color), base.rgb, camera.switches.x);
  let position: vec3<f32> = camera_view_position(in.clip.xy, in.clip.z);
  let fog: f32 = fog_amount_at(lighting, position, in.world.y);

  if (fog_amount(lighting, position) >= 1.0) {
    discard;
  }

  var color: vec3<f32> = in.light * texel * 2.0;

  if ((surface.flags & SURFACE_HAS_LIGHTMAP) != 0u) {
    let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
    let normal_world: vec3<f32> = normalize(rotation * normalize(in.normal));
    let lightmap: vec4<f32> =
      textureSampleLevel(textures[surface.textures[SLOT_LIGHTMAP]], texture_sampler, in.lightmap_uv, 0.0);
    var hemi: f32 = 1.0;

    if ((surface.flags & SURFACE_HAS_HEMI) != 0u) {
      hemi = textureSampleLevel(textures[surface.textures[SLOT_HEMI]], texture_sampler, in.lightmap_uv, 0.0).a;
    }

    let light: vec3<f32> = lighting.forward_ambient.rgb + lightmap.rgb + forward_sun(normal_world) * lightmap.a +
      forward_hemi(normal_world) * hemi;
    let environment: vec3<f32> = sky_reflection(reflect(normalize(rotation * position), normal_world));

    color = light * mix(environment, texel, base.a) * 2.0;
  }

  return composite(in.clip, surface.flags, texel, base.a * (1.0 - fog) * (1.0 - fog),
    picture_for_display(saturate(mix(color, fog_shown_from_eye(in.world), fog)), lighting.display), 0.0);
}

// Draws a faded surface as `model_distort` and a particle program do, unlit and unfogged, into the frame already
// tonemapped.
//
// Its colour and alpha are multiplied by the rim's fade, `1 - |dot(view, normal)|` in view space, or by
// `|dot(view, normal)|` for `model_distort_inv`. Only empty texels are discarded, as `clip` does. `particle_alphaonly`
// draws the faded alpha in every channel, whatever the texel's colour. The extended engine's `model_distort` also fogs
// the surface; the vanilla engine's does not.
fn faded_translucent(in: GBufferVarying, surface: Surface, base: vec4<f32>) -> TranslucencyOutput {
  let position: vec3<f32> = camera_view_position(in.clip.xy, in.clip.z);
  let facing: f32 = abs(dot(normalize(position), normalize(in.normal)));
  let fade: f32 = select(1.0 - facing, facing, (surface.flags & SURFACE_IS_FADED_FACING) != 0u);
  let alpha: f32 = base.a * fade;

  if (alpha <= surface.alpha_reference) {
    discard;
  }

  let texel: vec3<f32> = mix(untextured_color(surface.color), base.rgb, camera.switches.x);
  let drawn: vec3<f32> = select(texel * fade, vec3<f32>(alpha), (surface.flags & SURFACE_IS_FADED_ALPHA) != 0u);

  return composite(in.clip, surface.flags, drawn, alpha, picture_for_display(saturate(drawn), lighting.display), 0.0);
}

// Returns the fog's shown colour along the view to a world point.
fn fog_shown_from_eye(world: vec3<f32>) -> vec3<f32> {
  return fog_shown_toward(lighting, normalize(world - camera.position.xyz));
}

// Draws a blended model as the engine's forward pass does, into the frame already tonemapped: its light times its base,
// doubled.
//
// `model_def_lq` uses the base as it is, unfogged. `model_env_lq` mixes it towards its class's reflected cube, or the
// sky's where it names none, where its alpha is thin, fogs it, and fades its alpha by the fog's square.
fn model_translucent(in: GBufferVarying, surface: Surface, base: vec4<f32>) -> TranslucencyOutput {
  // Both passes test alpha against the reference or 0, so an empty texel is never blended.
  if (base.a <= surface.alpha_reference) {
    discard;
  }

  let texel: vec3<f32> = mix(untextured_color(surface.color), base.rgb, camera.switches.x);

  let position: vec3<f32> = camera_view_position(in.clip.xy, in.clip.z);
  let fog: f32 = fog_amount_at(lighting, position, in.world.y);

  if ((surface.flags & SURFACE_IS_ENVIRONMENT_MAPPED) == 0u) {
    let lit: vec3<f32> = saturate(in.light * texel * 2.0);

    // Height fog applies to `model_def_lq` too, with the alpha faded by the fog's square as in `model_env_lq`.
    if (lighting.height_fog.w > 0.5) {
      return composite(in.clip, surface.flags, texel, base.a * (1.0 - fog) * (1.0 - fog),
        picture_for_display(saturate(mix(lit, fog_shown_from_eye(in.world), fog)), lighting.display), 0.0);
    }

    return composite(in.clip, surface.flags, texel, base.a, picture_for_display(lit, lighting.display), 0.0);
  }

  if (fog_amount(lighting, position) >= 1.0) {
    discard;
  }

  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
  let reflected: vec3<f32> = reflect(normalize(rotation * position), normalize(rotation * normalize(in.normal)));
  var reflection: vec3<f32> = sky_reflection(reflected);

  if (surface.textures[SLOT_ENVIRONMENT] != 0u) {
    reflection =
      textureSampleLevel(environments[surface.textures[SLOT_ENVIRONMENT]], sky_clamp, cube_lookup(reflected), 0.0).rgb;
  }

  let color: vec3<f32> = in.light * mix(reflection, texel, base.a) * 2.0;

  return composite(in.clip, surface.flags, texel, base.a * (1.0 - fog) * (1.0 - fog),
    picture_for_display(saturate(mix(color, fog_shown_from_eye(in.world), fog)), lighting.display), 0.0);
}

// Blends a surface over display values by its flags: multiplied into what is behind it, added to it, or laid over it
// by its alpha. Fog fades an added or a multiplied surface into leaving what is behind it alone.
fn blend_shown(flags: u32, texel: vec3<f32>, alpha: f32, laid: vec3<f32>, fog: f32) -> TranslucencyOutput {
  var out: TranslucencyOutput;

  if ((flags & SURFACE_IS_MULTIPLIED) != 0u) {
    let factor: f32 = select(1.0, 2.0, (flags & SURFACE_IS_DOUBLED) != 0u);

    out.color = vec4<f32>(0.0);
    out.behind = vec4<f32>(mix(texel * factor, vec3<f32>(1.0), fog), 1.0);
  } else if ((flags & SURFACE_IS_ADDED) != 0u) {
    let weight: f32 = select(1.0, alpha, (flags & SURFACE_IS_WEIGHTED) != 0u);

    out.color = vec4<f32>(texel * weight * (1.0 - fog), 0.0);
    out.behind = vec4<f32>(1.0);
  } else {
    out.color = vec4<f32>(laid * alpha, 0.0);
    out.behind = vec4<f32>(vec3<f32>(1.0 - alpha), 1.0);
  }

  return out;
}

// Composites a surface over the frame at `clip` so that it shows as `blend_shown` blends it.
//
// `laid` is a blended surface's colour, already converted by `picture_for_display`; an added one is converted here. A
// surface behind another is not in the copy, but is in the frame the result blends with, so layers still add up.
fn composite(clip: vec4<f32>, flags: u32, texel: vec3<f32>, alpha: f32, laid: vec3<f32>, fog: f32)
  -> TranslucencyOutput {
  var out: TranslucencyOutput = blend_shown(flags, texel, alpha, laid, fog);

  if (!is_scene_linear()) {
    return out;
  }

  let behind: vec3<f32> = textureLoad(scene_behind, vec2<i32>(clip.xy), 0).rgb;

  if ((flags & SURFACE_IS_MULTIPLIED) != 0u) {
    out.behind = vec4<f32>(scene_multiplied(behind, out.behind.rgb), 1.0);
  } else if ((flags & SURFACE_IS_ADDED) != 0u) {
    out.color = vec4<f32>(scene_added(behind, picture_for_display(out.color.rgb, lighting.display)), 0.0);
  } else {
    let opacity: vec3<f32> = scene_opacity(behind, laid, alpha);

    out.color = vec4<f32>(scene_from_shown(laid) * opacity, 0.0);
    out.behind = vec4<f32>(1.0 - opacity, 1.0);
  }

  return out;
}

@fragment
fn fs_translucent(in: GBufferVarying) -> TranslucencyOutput {
  let at: Footprint = take_footprint(in);
  let sampled: vec4<f32> = base_texel(in, at);
  // A view that draws every surface solid uses an alpha of 1.
  let base: vec4<f32> = vec4<f32>(sampled.rgb, select(sampled.a, 1.0, camera.modes.z > 0.5));
  let surface: Surface = surfaces[in.surface];

  // The refractive glass pass draws glass after every translucent surface.
  if ((surface.flags & SURFACE_IS_GLASS) != 0u && lighting.engine.z > 0.5) {
    discard;
  }
  let is_lit: bool = lighting.params.y > 0.5;
  let is_blended: bool = (surface.flags & (SURFACE_IS_ADDED | SURFACE_IS_MULTIPLIED)) == 0u;

  if ((surface.flags & SURFACE_IS_FADED) != 0u && is_lit) {
    return faded_translucent(in, surface, base);
  }

  if ((surface.flags & SURFACE_IS_MODEL) != 0u && is_blended && is_lit) {
    return model_translucent(in, surface, base);
  }

  if (is_blended && is_lit && (surface.flags & SURFACE_IS_TERRAIN) == 0u) {
    return level_translucent(in, surface, base);
  }

  let position: vec3<f32> = camera_view_position(in.clip.xy, in.clip.z);
  let fog: f32 = select(0.0, fog_amount_at(lighting, position, in.world.y), is_lit);
  let is_past_fog: bool = is_lit && fog_amount(lighting, position) >= 1.0;

  // Discards below the surface's own alpha reference, and past total fog, where the engine's far plane ends.
  if (((surface.flags & SURFACE_IS_CUT_OUT) != 0u && base.a <= surface.alpha_reference) || is_past_fog) {
    discard;
  }

  let shaded: GBufferOutput = shade(in, base, at);
  let texel: vec3<f32> = mix(untextured_color(surface.color), base.rgb, camera.switches.x);
  let laid: vec3<f32> = select(shaded.albedo.rgb, lit_color(shaded, position, fog), is_lit);

  return composite(in.clip, surface.flags, texel, base.a, laid, fog);
}

// Draws a distorting surface's special pass into the distortion target, as `particle_distort` does: its distortion
// texture's offset, by the texture's alpha times the vertex program's fade.
//
// The fade is `0.9 |dot(view, normal)|` for `model_distort4glass`, so a pane seen edge on bends nothing. For a faded
// model it is the rim, `1 - |dot(view, normal)|`, or the facing fade, as in `model_distort` and `model_distort_inv`, so
// an artefact's shell bends only at its edge. The extended engine's `particle_distort.ps` also fades it by the squared
// remainder of the fog; the vanilla engine's does not.
@fragment
fn fs_translucent_distort(in: GBufferVarying) -> @location(0) vec4<f32> {
  let surface: Surface = surfaces[in.surface];
  let at: Footprint = take_footprint(in);
  let position: vec3<f32> = camera_view_position(in.clip.xy, in.clip.z);
  let facing: f32 = abs(dot(camera_view_ray(position), normalize(in.normal)));
  var fade: f32 = 0.9 * facing;

  if ((surface.flags & SURFACE_IS_FADED) != 0u) {
    fade = select(1.0 - facing, facing, (surface.flags & SURFACE_IS_FADED_FACING) != 0u);
  }

  let distort: vec4<f32> = sample_slot(surface.distortion, at.uv, at.dx, at.dy);
  var factor: f32 = distort.a * fade;

  if (lighting.engine.x > 0.5 && lighting.params.y > 0.5) {
    let left: f32 = 1.0 - fog_amount(lighting, position);

    factor *= left * left;
  }

  return vec4<f32>(distort.rgb, factor);
}

// Marks a selected translucent surface in the material target's alpha, for the present pass to outline, where a pick
// meets it (`fs_pick_translucent`): glass, not a glow. Nothing after the mip-chain bloom reads the other flags, so the
// mark replaces them.
@fragment
fn fs_translucent_selected(in: GBufferVarying) -> @location(0) vec4<f32> {
  let at: Footprint = take_footprint(in);
  let surface: Surface = surfaces[in.surface];
  let base: vec4<f32> = base_texel(in, at);

  if (!is_selected(in.entry) || (surface.flags & (SURFACE_IS_ADDED | SURFACE_IS_MULTIPLIED)) != 0u ||
    base.a <= max(surface.alpha_reference, PICK_SHOWN)) {
    discard;
  }

  return vec4<f32>(0.0, 0.0, 0.0, f32(GBUFFER_FLAG_SELECTED) / 255.0);
}

// Lays a wall mark into the G-buffer's albedo as `wmark` does: its base alone, at the top mip and clamped, unlit and
// unfogged, leaving the gloss. The albedo holds display values in every light, so nothing is converted. Nothing is cut
// either, since `simple.ps` reads no reference.
@fragment
fn fs_wallmark(in: GBufferVarying) -> TranslucencyOutput {
  let surface: Surface = surfaces[in.surface];
  var base: vec4<f32> = vec4<f32>(1.0);

  if ((surface.flags & SURFACE_HAS_BASE) != 0u) {
    base = textureSampleLevel(textures[surface.textures[SLOT_BASE]], texture_sampler, saturate(in.uv * surface.tiling), 0.0);
  }

  let texel: vec3<f32> = mix(untextured_color(surface.color), base.rgb, camera.switches.x);

  return blend_shown(surface.flags, texel, base.a, texel, 0.0);
}
