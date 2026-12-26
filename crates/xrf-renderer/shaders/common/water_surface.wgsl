enable wgpu_binding_array;

#import "common/camera"
#import "common/lighting"
#import "static/pulling"
#import "generated/structs"

// Vertex, fragment inputs and distortion shared by every water program. The water's uniform and depths are arguments,
// since each program declares its own group 3.

@group(1) @binding(0) var textures: binding_array<texture_2d<f32>>;
@group(1) @binding(1) var texture_sampler: sampler;

// Direction of the wave through the level (`watermove`), in renderer space, where the engine's `z` is negated.
const WAVE_DIRECTION: vec3<f32> = vec3<f32>(0.11, 0.13, -0.07);

// Direction of the scroll over the engine's `x` and `z` (`watermove_tc`), and its rate about a circle in radians per
// second of the water's clock, a tenth of `timers.z`. With the wave's `sin(time)` it repeats a whole number of times in
// `WaterUniform::PERIOD`.
const SCROLL_DIRECTION: vec2<f32> = vec2<f32>(0.2111, 0.2333);
const SCROLL_RATE: f32 = 0.1;

// `W_DISTORT_BASE_TILE_0` and `_1`, then `W_DISTORT_AMP_0` and `_1` (`shared/waterconfig.h`).
const LAYER_TILES: vec2<f32> = vec2<f32>(1.0, 1.1);
const LAYER_AMPLITUDES: vec2<f32> = vec2<f32>(0.15, 0.55);

// Distance behind the water where nothing was drawn, farther than any water is deep.
const FAR_BEHIND: f32 = 1e6;

struct WaterVarying {
  // Invariant, so the depth pass and the surface pass place each surface alike.
  @builtin(position) @invariant clip: vec4<f32>,
  // Position in renderer space, lifted by the wave.
  @location(0) world: vec3<f32>,
  @location(1) normal: vec3<f32>,
  @location(2) tangent: vec3<f32>,
  @location(3) binormal: vec3<f32>,
  @location(4) uv: vec2<f32>,
  // Baked light of the vertex, then its sun occlusion.
  @location(5) baked: vec4<f32>,
  @location(6) hemi: f32,
  @location(7) @interpolate(flat) surface: u32,
  // Position of the same point in the last frame's wave, for its motion.
  @location(8) previous: vec3<f32>,
};

struct WaterOutput {
  @location(0) color: vec4<f32>,
  // Offset of what is seen through the water, around a half, blended in at a half.
  @location(1) distortion: vec4<f32>,
  // Motion of the surface on the screen since the last frame, replacing that of what lies under it.
  @location(2) motion: vec2<f32>,
};

// Returns the vertex of every water program, lifted by the wave.
fn water_vertex(vertex_index: u32, instance_index: u32, water: Water) -> WaterVarying {
  let pulled: PulledVertex = pull(vertex_index, instance_index);
  let at: u32 = pulled.word;
  let place: Place = pulled.place;
  let matrix: mat4x4<f32> = place.transform;
  let linear: mat3x3<f32> = mat3x3<f32>(place.transform[0].xyz, place.transform[1].xyz, place.transform[2].xyz);
  let scale: vec3<f32> = vec3<f32>(dot(place.transform[0].xyz, place.transform[0].xyz), dot(place.transform[1].xyz, place.transform[1].xyz),
    dot(place.transform[2].xyz, place.transform[2].xyz));
  let binormal: vec4<f32> = unpack4x8unorm(words[at + VERTEX_BINORMAL]);
  let normal: vec4<f32> = unpack4x8unorm(words[at + VERTEX_NORMAL]);
  let tangent: vec4<f32> = unpack4x8unorm(words[at + VERTEX_TANGENT]);
  let position: vec3<f32> = vertex_position(words[at + VERTEX_POSITION], words[at + VERTEX_POSITION + 1u],
    words[at + VERTEX_POSITION + 2u]);
  // `D3DCOLOR`: blue, green, red and the sun's share.
  let color: vec4<f32> = unpack4x8unorm(words[at + VERTEX_EXTRA]);
  let flat_world: vec3<f32> = (matrix * vec4<f32>(position, 1.0)).xyz;
  let along: f32 = dot(flat_world, WAVE_DIRECTION * water.wave_speed);
  let world: vec3<f32> = flat_world + vec3<f32>(0.0, sin(water.time + along) * water.wave_height, 0.0);

  var out: WaterVarying;

  out.clip = camera.view_projection * vec4<f32>(world, 1.0);
  out.world = world;
  out.previous = flat_world + vec3<f32>(0.0, sin(water.previous_time + along) * water.wave_height, 0.0);
  out.normal = normalize(linear * (unpack_direction(normal) / scale));
  out.tangent = linear * unpack_direction(tangent);
  out.binormal = linear * unpack_direction(binormal);
  out.uv = baked_uv(words[at + VERTEX_UV], tangent, binormal);
  out.baked = vec4<f32>(color.zyx, color.w);
  out.hemi = normal.w * place.info.x + place.info.y;
  out.surface = pulled.surface;

  return out;
}

// Returns a normal layer's coordinates: the base's, tiled and scrolled around a circle (`watermove_tc`).
fn scrolled(base: vec2<f32>, world: vec3<f32>, tile: f32, amplitude: f32, water: Water) -> vec2<f32> {
  let angle: f32 = water.time * SCROLL_RATE + dot(vec2<f32>(world.x, -world.z), SCROLL_DIRECTION * amplitude);

  return base * tile + vec2<f32>(sin(angle), cos(angle)) * amplitude * water.ripple;
}

// Samples a slot's texture at `uv`, at the level the fragment's own derivatives pick.
fn sample_slot_implicit(slot: u32, uv: vec2<f32>) -> vec4<f32> {
  return textureSample(textures[slot], texture_sampler, uv);
}

// Fragment inputs shared by every water: its surface's textures, normals, view ray, fog, reflected sky directions,
// vertex light and the depth behind it.
struct WaterFragment {
  flags: u32,
  base: vec4<f32>,
  bent: vec3<f32>,
  foam: vec4<f32>,
  offset_texel: vec2<f32>,
  normal: vec3<f32>,
  surface_normal: vec3<f32>,
  to_point: vec3<f32>,
  // Position in view space.
  position: vec3<f32>,
  fog: f32,
  reflected: vec3<f32>,
  remapped: vec3<f32>,
  light: vec3<f32>,
  // Depth of the G-buffer under the fragment, and its distance behind the surface along the view.
  stored: f32,
  depth: f32,
};

// Reads a fragment's surface. Discards the fragment where the fog is total or a nearer fold of the surface covers it.
fn read_water(
  in: WaterVarying,
  water: Water,
  lighting: Lighting,
  depth_target: texture_depth_2d,
  nearest_water: texture_depth_2d,
) -> WaterFragment {
  let surface: Surface = surfaces[in.surface];
  let flags: u32 = surface.flags;
  let first: vec2<f32> = scrolled(in.uv, in.world, LAYER_TILES.x, LAYER_AMPLITUDES.x, water);
  let second: vec2<f32> = scrolled(in.uv, in.world, LAYER_TILES.y, LAYER_AMPLITUDES.y, water);
  // Sampled before any branch, for uniform derivatives. The texture of an unbound slot is ignored below.
  let sampled: vec4<f32> = sample_slot_implicit(surface.textures[SLOT_BASE], in.uv);
  let normals: vec3<f32> = sample_slot_implicit(surface.textures[SLOT_WATER_NORMAL], first).xyz + sample_slot_implicit(surface.textures[SLOT_WATER_NORMAL], second).xyz - 1.0;
  let foam_texel: vec4<f32> = sample_slot_implicit(surface.textures[SLOT_FOAM], in.uv);
  let distorted: vec2<f32> = (sample_slot_implicit(surface.textures[SLOT_DISTORTION], first).xy +
    sample_slot_implicit(surface.textures[SLOT_DISTORTION], second).xy) * 0.5;
  let is_textured: f32 = camera.switches.x;
  var out: WaterFragment;

  out.flags = flags;
  out.base = vec4<f32>(mix(untextured_color(surface.color), sampled.rgb, is_textured), sampled.a);
  out.bent = select(vec3<f32>(0.0, 0.0, 1.0), normals, (flags & SURFACE_HAS_WATER_NORMAL) != 0u);
  out.foam = select(vec4<f32>(0.0), foam_texel, (flags & SURFACE_HAS_FOAM) != 0u);
  out.offset_texel = select(vec2<f32>(0.5), distorted, (flags & SURFACE_HAS_DISTORTION) != 0u);
  out.normal = normalize(in.normal);
  out.surface_normal = normalize(in.tangent * out.bent.x + in.binormal * out.bent.y + out.normal * out.bent.z);
  out.to_point = camera_world_ray(in.world);
  out.position = (camera.view * vec4<f32>(in.world, 1.0)).xyz;
  out.fog = select(0.0, fog_amount_at(lighting, out.position, in.world.y), lighting.params.y > 0.5);

  // Nothing but the sky is drawn past total fog, nor a fold of the surface behind a nearer one, whatever the drawing
  // order.
  let is_past_fog: bool = lighting.params.y > 0.5 && fog_amount(lighting, out.position) >= 1.0;

  if (is_past_fog || in.clip.z < textureLoad(nearest_water, vec2<i32>(in.clip.xy), 0)) {
    discard;
  }

  // `vreflect.y = vreflect.y * 2 - 1`: the remapping of the DirectX 11 programs, which the fresnel reads too.
  out.reflected = reflect(out.to_point, out.surface_normal);
  out.remapped = vec3<f32>(out.reflected.x, out.reflected.y * 2.0 - 1.0, out.reflected.z);

  // `c0`: the vertex's baked light, the hemisphere by its occlusion, the sun by its own, and the ambient. The lights
  // are the weather's raw ones, as `L_hemi_color`, `L_sun_color` and `L_ambient` bind them, without the console's light
  // scales or combine's doubling and floor.
  let normal_view: vec3<f32> = (camera.view * vec4<f32>(out.normal, 0.0)).xyz;

  out.light = in.baked.rgb + lighting.forward_hemi.rgb * (0.5 + out.normal.y * 0.5) * in.hemi +
    lighting.forward_sun.rgb * dot(normal_view, lighting.to_sun.xyz) * in.baked.a + lighting.forward_ambient.rgb;
  out.stored = textureLoad(depth_target, vec2<i32>(in.clip.xy), 0);

  let behind: f32 = select(-camera_view_position(in.clip.xy, out.stored).z, FAR_BEHIND, out.stored <= 0.0);

  out.depth = behind + out.position.z;

  return out;
}

// Returns the distortion of `waterd.ps`: the distortion map at the normal layers' coordinates, zero where the base is
// opaque, faded over shallow soft water, then halved. It has no effect while the water does not distort.
fn write_distortion(fragment: WaterFragment, water: Water) -> vec4<f32> {
  let is_soft: bool = (fragment.flags & SURFACE_IS_SOFT_WATER) != 0u;
  let opaque: vec2<f32> = mix(fragment.offset_texel, vec2<f32>(0.5), fragment.base.a);
  let shoal: vec2<f32> = mix(vec2<f32>(0.5), opaque, saturate(fragment.depth * 5.0));
  let offset: vec2<f32> = select(opaque, mix(opaque, shoal, water.soft), is_soft);

  return vec4<f32>(offset * 0.5 + 0.25, select(0.08, 0.0, is_soft), 0.5 * water.distorted);
}
