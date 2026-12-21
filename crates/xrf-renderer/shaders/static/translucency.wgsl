enable dual_source_blending;

#import "static/gbuffer"
#import "common/scene_light"
#import "common/display_transform"
#import "common/hmodel"
#import "common/fog_colour"
#import "common/sky_box"
#import "common/sun_shadow"

// Static surfaces composited over the lit frame, as the engine's forward passes draw them after the deferred ones: a
// blended level surface as `lmapE` or `vert` lights it, a spawned model's per vertex as `model_def_lq` or
// `model_env_lq` lights it, each into the frame already tonemapped; added and multiplied ones as their texture reads,
// fading into the fog by leaving what is behind them; and wall marks laid into the G-buffer's albedo before any light.
// Every blend is one equation, the surface's colour plus what is behind it times a second colour, so one pipeline a
// target draws them all.

#import "generated/static/translucency"
// The sky's own bind group, of which both skies, the irradiance cubes and their sampler are read.
@group(4) @binding(0) var sky_cube_0: texture_cube<f32>;
@group(4) @binding(1) var sky_cube_1: texture_cube<f32>;
@group(4) @binding(2) var sky_environment_0: texture_cube<f32>;
@group(4) @binding(3) var sky_environment_1: texture_cube<f32>;
@group(4) @binding(6) var sky_clamp: sampler;
// The cubes environment-mapped models mix toward, `s_env`, by the slot a surface names; the first stands for none.
@group(4) @binding(8) var environments: binding_array<texture_cube<f32>, 16>;

struct TranslucencyOutput {
  // What the surface adds.
  @location(0) @blend_src(0) color: vec4<f32>,
  // What is behind it is multiplied by.
  @location(0) @blend_src(1) behind: vec4<f32>,
};

// A blended surface lit as the deferred frame lights it, the sun weighed by the lightmap's own term, then fogged and
// tonemapped as `combine_2` finishes a colour.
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

// A spawned model's vertex lit as the engine's forward model passes light theirs, per vertex: by its object's sky share
// over the up-facing hemisphere, the ambient, and the sun where it reaches. The engine casts one ray an object toward
// the sun; this reads the cascades at the vertex.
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

// A level surface's vertex with the light `vert.vs` gives a vertex-lit one: its baked colour, the hemisphere by its
// occlusion, the sun by its share, and the ambient. A lightmapped one is lit by its lightmap in the fragment instead.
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

// `v_hemi`: the hemisphere's colour by how far a world normal faces up.
fn forward_hemi(normal_world: vec3<f32>) -> vec3<f32> {
  return lighting.forward_hemi.rgb * (0.5 + 0.5 * normal_world.y);
}

// `v_sun`: the sun's colour by how far a world normal faces it. Clamped at none, as the forward models' is: the
// engine's leaves it unclamped, and on a pane facing away from the sun it cancels the hemisphere and the ambient.
fn forward_sun(normal_world: vec3<f32>) -> vec3<f32> {
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));

  return lighting.forward_sun.rgb * saturate(dot(normal_world, normalize(rotation * lighting.to_sun.xyz)));
}

// The sky's cube a world direction reflects, between the two keyframes as the sky itself is.
fn sky_reflection(reflected: vec3<f32>) -> vec3<f32> {
  let lookup: vec3<f32> = cube_lookup(reflected);

  return mix(textureSampleLevel(sky_cube_0, sky_clamp, lookup, 0.0).rgb,
    textureSampleLevel(sky_cube_1, sky_clamp, lookup, 0.0).rgb, lighting.sky.w);
}

// A blended level surface as the engine draws it forward, into the frame already tonemapped: `lmapE` by its lightmap's
// colour, the sun by the lightmap's share and the hemisphere by its hemisphere lightmap, its base mixed toward the
// sky's cube, reflected, where its alpha is thin; `vert` by the light its vertices carry; both doubled, fogged, and
// their alpha faded by the fog's square. Both test alpha against the reference, none for most, so what the texture
// leaves empty is never blended.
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

  return composite(surface.flags, texel, base.a * (1.0 - fog) * (1.0 - fog),
    picture_for_display(saturate(mix(color, fog_shown_from_eye(in.world), fog)), lighting.display), 0.0,
    lighting.display);
}

// A faded surface as `model_distort` colours it and a particle program draws it, into the frame already tonemapped:
// unlit and unfogged, its texel times the fade in colour and alpha, which is `1 - |dot(view, normal)|` in view space,
// the rim's, or `|dot(view, normal)|` facing the eye for `model_distort_inv`; tested against nothing, as `clip` keeps
// all but an empty texel. `particle_alphaonly` draws its faded alpha alone in every channel, a grey whatever the texel's
// colour. The extended engine's `model_distort` also fogs it; the vanilla engine's does not.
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

  return composite(surface.flags, drawn, alpha, picture_for_display(saturate(drawn), lighting.display), 0.0,
    lighting.display);
}

// The fog's colour as shown along the view to a world point.
fn fog_shown_from_eye(world: vec3<f32>) -> vec3<f32> {
  return fog_shown_toward(lighting, normalize(world - camera.position.xyz));
}

// A blended model as the engine draws it forward, into the frame already tonemapped: its light times its base, doubled.
// `model_def_lq` takes the base as it is, unfogged; `model_env_lq` mixes it toward its class's cube, reflected, where
// its alpha is thin (the sky's where it names none), fogs it, and fades its alpha by the fog's square.
fn model_translucent(in: GBufferVarying, surface: Surface, base: vec4<f32>) -> TranslucencyOutput {
  // Both passes test alpha, against the reference or none, so what the texture leaves empty is never blended.
  if (base.a <= surface.alpha_reference) {
    discard;
  }

  let texel: vec3<f32> = mix(untextured_color(surface.color), base.rgb, camera.switches.x);

  let position: vec3<f32> = camera_view_position(in.clip.xy, in.clip.z);
  let fog: f32 = fog_amount_at(lighting, position, in.world.y);

  if ((surface.flags & SURFACE_IS_ENVIRONMENT_MAPPED) == 0u) {
    let lit: vec3<f32> = saturate(in.light * texel * 2.0);

    // The height fog fogs `model_def_lq` too, its alpha fading by the fog's square as `model_env_lq`'s does.
    if (lighting.height_fog.w > 0.5) {
      return composite(surface.flags, texel, base.a * (1.0 - fog) * (1.0 - fog),
        picture_for_display(saturate(mix(lit, fog_shown_from_eye(in.world), fog)), lighting.display), 0.0,
        lighting.display);
    }

    return composite(surface.flags, texel, base.a, picture_for_display(lit, lighting.display), 0.0, lighting.display);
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

  return composite(surface.flags, texel, base.a * (1.0 - fog) * (1.0 - fog),
    picture_for_display(saturate(mix(color, fog_shown_from_eye(in.world), fog)), lighting.display), 0.0,
    lighting.display);
}

// A surface composited by its flags: multiplied into what is behind it, added to it, or laid over it by its alpha,
// `laid` being what a blended one lays, as the colour `scene_from_shown` takes into the scene: the forward passes'
// pictures come in through the frame's display (`picture_for_display`) before they reach it, and so does an added
// texel here, under `display`. Fog fades each into leaving what is behind it alone, and its alpha is kept; a multiplied
// one stays the factor it is.
fn composite(flags: u32, texel: vec3<f32>, alpha: f32, laid: vec3<f32>, fog: f32, display: vec4<f32>)
  -> TranslucencyOutput {
  var out: TranslucencyOutput;

  if ((flags & SURFACE_IS_MULTIPLIED) != 0u) {
    let factor: f32 = select(1.0, 2.0, (flags & SURFACE_IS_DOUBLED) != 0u);

    out.color = vec4<f32>(0.0);
    out.behind = vec4<f32>(mix(authored_colour(texel * factor), vec3<f32>(1.0), fog), 1.0);
  } else if ((flags & SURFACE_IS_ADDED) != 0u) {
    let weight: f32 = select(1.0, alpha, (flags & SURFACE_IS_WEIGHTED) != 0u);

    out.color = vec4<f32>(scene_from_shown(picture_for_display(texel * weight * (1.0 - fog), display)), 0.0);
    out.behind = vec4<f32>(1.0);
  } else {
    out.color = vec4<f32>(scene_from_shown(laid) * alpha, 0.0);
    out.behind = vec4<f32>(vec3<f32>(1.0 - alpha), 1.0);
  }

  return out;
}

@fragment
fn fs_translucent(in: GBufferVarying) -> TranslucencyOutput {
  let at: Footprint = take_footprint(in);
  let sampled: vec4<f32> = base_texel(in, at);
  // A view drawing every surface solid takes its alpha as whole.
  let base: vec4<f32> = vec4<f32>(sampled.rgb, select(sampled.a, 1.0, camera.modes.z > 0.5));
  let surface: Surface = surfaces[in.surface];

  // The refractive glass draws its own after every translucent surface.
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

  // Its own reference where it has one; and past total fog, nothing, as the far plane ends there.
  if (((surface.flags & SURFACE_IS_CUT_OUT) != 0u && base.a <= surface.alpha_reference) || is_past_fog) {
    discard;
  }

  let shaded: GBufferOutput = shade(in, base, at);
  let texel: vec3<f32> = mix(untextured_color(surface.color), base.rgb, camera.switches.x);
  let laid: vec3<f32> = select(shaded.albedo.rgb, lit_color(shaded, position, fog), is_lit);

  return composite(surface.flags, texel, base.a, laid, fog, lighting.display);
}

// A distorting surface's special pass as `particle_distort` draws it into the distortion target: its distortion
// texture's offset, by its alpha times the vertex's fade. The fade is its vertex program's: `model_distort4glass`'s
// `0.9 |dot(view, normal)|`, so a pane seen edge on bends nothing; a faded model's rim, `1 - |dot(view, normal)|`, or
// its facing fade, as `model_distort` and `model_distort_inv` colour it, so an artefact's shell bends and blurs at its
// edge alone. On the extended engine it fades into the fog by what is left of it, squared, as its `particle_distort.ps`
// fades it (the vanilla engine's does not).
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

// A selected translucent surface's mark in the material target's alpha, which the present outlines the selection by, as
// the G-buffer marks what it draws: where a pick meets it (`fs_pick_translucent`), glass and not a glow. Past the
// mip-chain bloom nothing else reads the marks, so the mark stands alone.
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

// A wall mark laid into the G-buffer's albedo as `wmark` lays it: its base alone, at its top level and clamped, unlit
// and unfogged, the gloss left alone, never through a display. Nothing cuts it, as `simple.ps` reads no reference.
@fragment
fn fs_wallmark(in: GBufferVarying) -> TranslucencyOutput {
  let surface: Surface = surfaces[in.surface];
  var base: vec4<f32> = vec4<f32>(1.0);

  if ((surface.flags & SURFACE_HAS_BASE) != 0u) {
    base = textureSampleLevel(textures[surface.textures[SLOT_BASE]], texture_sampler, saturate(in.uv * surface.tiling), 0.0);
  }

  let texel: vec3<f32> = mix(untextured_color(surface.color), base.rgb, camera.switches.x);

  return composite(surface.flags, texel, base.a, texel, 0.0, DISPLAY_UNGRADED);
}
