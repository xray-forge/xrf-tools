enable wgpu_binding_array;

#import "common/camera"
#import "common/cut_out"
#import "common/octahedral"
#import "common/gloss"
#import "grass/records"
#import "grass/tuft"
#import "generated/grass/draw"

// Draws a model's sorted tufts into the G-buffer from both sides, each placed, turned, scaled and swayed, lit by its
// slot's sky and sun, and cut out at its alpha reference.
//
// Follows `deffer_detail_w_flat.vs` and `deffer_detail_s_flat.vs` with `deffer_base_aref_flat.ps`.

// Texture cache at group 1, as every static draw binds it.
@group(1) @binding(0) var textures: binding_array<texture_2d<f32>>;
@group(1) @binding(1) var texture_sampler: sampler;

// Model drawn, wrapped in a struct because the HLSL backend takes immediates only as one.
struct GrassDraw {
  model: u32,
};

var<immediate> draw: GrassDraw;

// Distance below a tuft's foot its normals point from, in metres. It must stay above zero.
const NORMAL_DROP: f32 = 0.75;

struct GrassVarying {
  // Invariant, so the quad overdraw's replay (`grass/triangle_ids`) matches this depth exactly.
  @builtin(position) @invariant clip: vec4<f32>,
  @location(0) normal: vec3<f32>,
  @location(1) uv: vec2<f32>,
  @location(2) hemi: f32,
  @location(3) sun: f32,
  // World position of the vertex, and its offset from the frame before.
  @location(4) world: vec3<f32>,
  @location(5) moved: vec3<f32>,
  // Whether the tuft is lit as foliage.
  @location(6) @interpolate(flat) flora: f32,
};

struct GrassOutput {
  @location(0) albedo: vec4<f32>,
  @location(1) normal: vec2<f32>,
  @location(2) material: vec4<f32>,
  @location(3) motion: vec2<f32>,
};

// Returns the world position of a model vertex of the sorted tuft `instance_index`, swayed and bent by the wind of this
// frame, or of the frame before where `is_previous`.
fn grass_world(position: vec3<f32>, instance_index: u32, is_previous: bool) -> vec3<f32> {
  let place: vec4<f32> = sorted[instance_index * 2u];
  let look: vec4<f32> = sorted[instance_index * 2u + 1u];
  let model: GrassModel = models[draw.model];
  let stance: TuftStance = tuft_stance(wind, look);
  let standing: vec3<f32> = tuft_standing(place, look.x, stance, position);
  let share: f32 = position.y / max(model.shape.w, 0.0001);
  let bending: vec4<f32> = select(wind.bending, wind.previous_bending, is_previous);
  var bent: vec3<f32> = tuft_swayed(wind, standing, place.y, stance.waving, share, is_previous);

  for (var slot: u32 = 0u; slot < u32(bending.w); slot++) {
    let at: vec4<f32> = select(wind.benders[slot * 2u], wind.previous_benders[slot * 2u], is_previous);
    let way: vec4<f32> = select(wind.benders[slot * 2u + 1u], wind.previous_benders[slot * 2u + 1u], is_previous);

    bent = tuft_bent(bent, standing.y - place.y, bending, at, way);
  }

  return bent;
}

@vertex
fn vs_grass(@location(0) position: vec3<f32>, @location(1) uv: vec2<f32>,
  @builtin(instance_index) instance_index: u32) -> GrassVarying {
  let place: vec4<f32> = sorted[instance_index * 2u];
  let look: vec4<f32> = sorted[instance_index * 2u + 1u];
  let stance: TuftStance = tuft_stance(wind, look);
  let current: vec3<f32> = grass_world(position, instance_index, false);
  let view: mat3x3<f32> = mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz);
  var out: GrassVarying;

  out.clip = camera.view_projection * vec4<f32>(current, 1.0);
  // Points from below the foot to the vertex, so a tuft is lit from above and a little outward, as in the engine.
  out.normal = view * normalize(current - (place.xyz - stance.ground * NORMAL_DROP));
  out.uv = uv;
  out.hemi = look.y;
  out.sun = look.z;
  out.world = current;
  out.moved = grass_world(position, instance_index, true) - current;
  out.flora = select(0.0, 1.0, wind.foliage_flora.w > 0.5);

  return out;
}

@fragment
fn fs_grass(in: GrassVarying) -> GrassOutput {
  let model: GrassModel = models[draw.model];
  let dx: vec2<f32> = dpdx(in.uv) * texture_footprint_scale();
  let dy: vec2<f32> = dpdy(in.uv) * texture_footprint_scale();
  let base: vec4<f32> = textureSampleGrad(textures[model.texture], texture_sampler, in.uv, dx, dy);

  if (is_alpha_cut(base.a, vec2<f32>(textureDimensions(textures[model.texture])), dx, dy, model.alpha_reference)) {
    discard;
  }

  var out: GrassOutput;

  // White without textures, since grass has no flat colour.
  let is_flora: bool = in.flora > 0.5;
  // The foliage normal leans up, so the sun lights a tuft from above and through it from behind.
  let up: vec3<f32> = (camera.view * vec4<f32>(0.0, 1.0, 0.0, 0.0)).xyz;
  let normal: vec3<f32> = select(normalize(in.normal), normalize(normalize(in.normal) + up), is_flora);

  out.albedo = vec4<f32>(mix(untextured_color(vec3<f32>(1.0)), base.rgb, camera.switches.x), DEFAULT_GLOSS);
  out.normal = octahedral_encode(normal);
  let flags: f32 = encode_gbuffer_flags(false, false, is_flora, false, false, true, is_moved(in.moved));

  out.material = vec4<f32>(in.hemi, in.sun, GRASS_MATERIAL_SLICE, flags + f32(GBUFFER_FLAG_GRASS) / 255.0);
  out.motion = camera_motion(in.world, in.world + in.moved);

  return out;
}
