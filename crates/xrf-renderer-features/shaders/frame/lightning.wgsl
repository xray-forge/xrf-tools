#import "common/camera"
#import "common/scene_light"
#import "common/display_transform"
#import "common/quad"

// Bolt of lightning, drawn over the finished scene and tested against its depth: its model placed by the strike with
// shifted texture coordinates, and two glows facing the view, each in its own blend.

// The strike, the draw's texture, and the bolt's model in renderer space (position, then coordinate per vertex).
#import "generated/frame/lightning"

struct LightningVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) uv: vec2<f32>,
  // Factor on the texel's colour and alpha.
  @location(1) opacity: f32,
};

@vertex
fn vs_model(@builtin(vertex_index) vertex_index: u32) -> LightningVarying {
  let index: u32 = model_indices[vertex_index];
  let local: vec3<f32> = model_vertices[index * 2u].xyz;
  let world: vec3<f32> = strike.position.xyz + strike.axes[0].xyz * local.x + strike.axes[1].xyz * local.y +
    strike.axes[2].xyz * local.z;
  var out: LightningVarying;

  out.clip = camera.view_projection * vec4<f32>(world, 1.0);
  out.uv = model_vertices[index * 2u + 1u].xy + vec2<f32>(0.0, strike.shift.x);
  out.opacity = 1.0;

  return out;
}

// Emits a glow's quad, facing the view. Its right top corner has the first texel.
fn glow(vertex_index: u32, position: vec3<f32>, extent: vec4<f32>) -> LightningVarying {
  var corners: array<vec2<f32>, 6> = QUAD_CORNERS;
  let corner: vec2<f32> = corners[vertex_index % 6u];
  let right: vec3<f32> = vec3<f32>(camera.view[0].x, camera.view[1].x, camera.view[2].x);
  let up: vec3<f32> = vec3<f32>(camera.view[0].y, camera.view[1].y, camera.view[2].y);
  let world: vec3<f32> = position + right * corner.x * extent.x + up * corner.y * extent.y;
  var out: LightningVarying;

  out.clip = camera.view_projection * vec4<f32>(world, 1.0);
  out.uv = (1.0 - corner) * 0.5;
  out.opacity = extent.z;

  return out;
}

@vertex
fn vs_glow_top(@builtin(vertex_index) vertex_index: u32) -> LightningVarying {
  return glow(vertex_index, strike.top.xyz, strike.top_extent);
}

@vertex
fn vs_glow_center(@builtin(vertex_index) vertex_index: u32) -> LightningVarying {
  return glow(vertex_index, strike.center.xyz, strike.center_extent);
}

// Draws the bolt's texel, a picture painted for the display and converted like the sky (`picture_for_display`).
@fragment
fn fs_lightning(in: LightningVarying) -> @location(0) vec4<f32> {
  let drawn: vec4<f32> = textureSample(strike_texture, strike_sampler, in.uv) * in.opacity;

  return vec4<f32>(scene_from_shown(picture_for_display(drawn.rgb, lighting.display)), drawn.a);
}

// Draws a multiplied bolt's texel unconverted, since it is a factor on the scene, not a colour.
@fragment
fn fs_lightning_multiplied(in: LightningVarying) -> @location(0) vec4<f32> {
  return textureSample(strike_texture, strike_sampler, in.uv) * in.opacity;
}
