#import "common/camera"
#import "common/lighting"
#import "common/present"

// Overlays drawn unlit over a viewport's finished frame in the window's pass: triangles hidden by the scene, line
// segments and points optionally so, the sun as a disc, and the wires and icons of the level objects' helpers, faint
// where the scene hides them.
//
// They are placed without the temporal jitter (`motion_current`), so they hold still under a temporal resolve; the
// jitter does not change depth, so the depth test still holds. Segments and points are sized in CSS pixels
// (`present.scale`) and clamped to the far plane instead of clipped, so a ring a kilometre away draws whole.

#import "generated/frame/overlay"

// Distance of the sun's disc in metres, inside the far plane.
const SUN_REACH: f32 = 1000.0;

struct LineVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) color: vec3<f32>,
  // 1 where the scene in front hides the line.
  @location(1) @interpolate(flat) is_depth_tested: u32,
};

// Clamps a clip position to the far plane, zero in reversed depth.
fn hold_at_far_plane(clip: vec4<f32>) -> vec4<f32> {
  return vec4<f32>(clip.xy, max(clip.z, 0.0), clip.w);
}

// Emits a segment's quad, `width` CSS pixels wide and extended by half that at each end, so a ring's segments meet. The
// part behind the near plane is cut first, since a point behind the eye has no screen position to widen from.
@vertex
fn vs_line(
  @builtin(vertex_index) index: u32,
  @location(0) start: vec3<f32>,
  @location(1) start_color: vec4<f32>,
  @location(2) width: f32,
  @location(3) end: vec3<f32>,
  @location(4) end_color: vec4<f32>,
) -> LineVarying {
  // The segment's end, then the side of it.
  var corners: array<vec2<f32>, 6> = array<vec2<f32>, 6>(
    vec2<f32>(0.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
    vec2<f32>(0.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0),
  );
  var out: LineVarying;
  var head: vec4<f32> = camera.motion_current * vec4<f32>(start, 1.0);
  var tail: vec4<f32> = camera.motion_current * vec4<f32>(end, 1.0);
  // Distance of each end past the near plane, which lies where the reversed depth equals `w`.
  let head_front: f32 = head.w - head.z;
  let tail_front: f32 = tail.w - tail.z;

  if (head_front < 0.0 && tail_front < 0.0) {
    out.clip = vec4<f32>(0.0);

    return out;
  }

  if (head_front < 0.0) {
    head = mix(head, tail, head_front / (head_front - tail_front));
  } else if (tail_front < 0.0) {
    tail = mix(tail, head, tail_front / (tail_front - head_front));
  }

  let corner: vec2<f32> = corners[index];
  let is_tail: bool = corner.x > 0.5;
  let along_pixels: vec2<f32> = (tail.xy / tail.w - head.xy / head.w) * present.size;
  let along: vec2<f32> = select(vec2<f32>(1.0, 0.0), normalize(along_pixels), dot(along_pixels, along_pixels) > 1e-6);
  let across: vec2<f32> = vec2<f32>(-along.y, along.x);
  let half_width: f32 = 0.5 * width * present.scale;
  let offset: vec2<f32> = (across * corner.y + along * select(-1.0, 1.0, is_tail)) * half_width;
  let at: vec4<f32> = select(head, tail, is_tail);
  let color: vec4<f32> = select(start_color, end_color, is_tail);

  // Clip space spans two units over the view's size, times `w`.
  out.clip = hold_at_far_plane(vec4<f32>(at.xy + offset * 2.0 / present.size * at.w, at.z, at.w));
  out.color = color.rgb;
  out.is_depth_tested = u32(start_color.a > 0.5);

  return out;
}

@fragment
fn fs_line(in: LineVarying) -> @location(0) vec4<f32> {
  if (in.is_depth_tested != 0u) {
    let texel: vec2<i32> = to_drawn_texel(floor(in.clip.xy - present.origin), camera.viewport.xy, present.size);

    // Depth is reversed, so a larger value is in front.
    if (textureLoad(depth_target, texel, 0) > in.clip.z) {
      discard;
    }
  }

  return vec4<f32>(in.color, 1.0);
}

struct PointVarying {
  @builtin(position) clip: vec4<f32>,
  // Position in the disc's square, from -1 to 1.
  @location(0) corner: vec2<f32>,
  @location(1) @interpolate(flat) color: vec3<f32>,
  // Depth of the point's centre, which hides a tested disc as a whole.
  @location(2) @interpolate(flat) depth: f32,
  @location(3) @interpolate(flat) is_depth_tested: u32,
};

// Emits a point's square, `point.w` CSS pixels in radius, clamped to the far plane.
@vertex
fn vs_point(@builtin(vertex_index) index: u32, @location(0) point: vec4<f32>, @location(1) color: vec4<f32>)
  -> PointVarying {
  var corners: array<vec2<f32>, 6> = array<vec2<f32>, 6>(
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
  );
  let center: vec4<f32> = camera.motion_current * vec4<f32>(point.xyz, 1.0);
  let corner: vec2<f32> = corners[index];
  var out: PointVarying;

  let held: vec4<f32> = hold_at_far_plane(center);

  out.clip = vec4<f32>(held.xy + corner * point.w * present.scale / present.size * held.w, held.z, held.w);
  out.corner = corner;
  out.color = color.rgb;
  out.depth = held.z / held.w;
  out.is_depth_tested = u32(color.a > 0.5);

  return out;
}

@fragment
fn fs_point(in: PointVarying) -> @location(0) vec4<f32> {
  if (length(in.corner) > 1.0) {
    discard;
  }

  if (in.is_depth_tested != 0u) {
    let texel: vec2<i32> = to_drawn_texel(floor(in.clip.xy - present.origin), camera.viewport.xy, present.size);

    // Depth is reversed, so a larger value is in front.
    if (textureLoad(depth_target, texel, 0) > in.depth) {
      discard;
    }
  }

  return vec4<f32>(in.color, 1.0);
}

struct TriangleVarying {
  @builtin(position) clip: vec4<f32>,
  // Colour, then opacity.
  @location(0) @interpolate(flat) color: vec4<f32>,
};

// Emits one corner of a triangle.
@vertex
fn vs_triangle(@location(0) position: vec3<f32>, @location(1) color: vec4<f32>) -> TriangleVarying {
  var out: TriangleVarying;

  out.clip = hold_at_far_plane(camera.motion_current * vec4<f32>(position, 1.0));
  out.color = color;

  return out;
}

// Draws a triangle where the scene does not hide it, with a helper's slack, as most lie on the surface they mark.
@fragment
fn fs_triangle(in: TriangleVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = to_drawn_texel(floor(in.clip.xy - present.origin), camera.viewport.xy, present.size);

  if (is_helper_hidden(textureLoad(depth_target, texel, 0), in.clip.z)) {
    discard;
  }

  return in.color;
}

// Share of the draw distance over which a helper stays opaque; it fades out over the rest.
const HELPER_FADE_START: f32 = 0.75;

// Mix towards white of a selected helper, which sets it apart from others of its kind; a hovered one gets half.
const HELPER_SELECTED_LIFT: f32 = 0.5;

struct HelperVarying {
  @builtin(position) clip: vec4<f32>,
  @location(0) world: vec3<f32>,
  // sRGB colour, then 1 where the object is selected and 0.5 where it is hovered (`HelperVertex`).
  @location(1) @interpolate(flat) color: vec4<f32>,
  // Draw distance, zero for unlimited, then the opacity behind the scene.
  @location(2) @interpolate(flat) fade: vec2<f32>,
};

// Emits one end of a wire. The vertex's object id serves only the pick pass.
@vertex
fn vs_helper(@location(0) position: vec3<f32>, @location(1) color: vec4<f32>, @location(2) fade: vec2<f32>)
  -> HelperVarying {
  var out: HelperVarying;

  out.clip = camera.motion_current * vec4<f32>(position, 1.0);
  out.world = position;
  out.color = color;
  out.fade = fade;

  return out;
}

// Distance the scene must be in front of a helper to hide it: a constant in metres, and a share of the helper's
// distance. It covers what a texel of the jittered depth spans on slanted ground; without it, a helper lying on the
// surface it marks (a patrol link, a cover on the floor) flickers with the jitter.
const HELPER_HIDDEN_SLACK: f32 = 0.2;
const HELPER_HIDDEN_SHARE: f32 = 0.02;

// Returns whether the scene's depth at a texel hides a helper at `depth`, both reversed.
fn is_helper_hidden(scene: f32, depth: f32) -> bool {
  if (scene <= depth) {
    return false;
  }

  let distance: f32 = camera_view_distance(depth);

  return camera_view_distance(scene) < distance - (HELPER_HIDDEN_SLACK + distance * HELPER_HIDDEN_SHARE);
}

// Returns the opacity of a helper at a world position: full where visible, its occluded strength where `is_hidden`, and
// fading out towards its draw distance. A selected or hovered helper stays full when hidden.
fn helper_shown(is_hidden: bool, color: vec4<f32>, fade: vec2<f32>, world: vec3<f32>) -> f32 {
  let is_singled: bool = color.a > 0.0;
  let reach: f32 = fade.x;
  let distance: f32 = length(world - camera.position.xyz);
  let faded: f32 = select(1.0 - smoothstep(reach * HELPER_FADE_START, reach, distance), 1.0, reach <= 0.0);

  return select(1.0, select(fade.y, 1.0, is_singled), is_hidden) * faded;
}

// Returns a helper's colour, lifted towards white when its object is selected or hovered.
fn helper_colour(color: vec4<f32>) -> vec3<f32> {
  return mix(color.rgb, vec3<f32>(1.0), HELPER_SELECTED_LIFT * color.a);
}

// Draws a helper's wire, testing each fragment against the scene.
@fragment
fn fs_helper(in: HelperVarying) -> @location(0) vec4<f32> {
  let texel: vec2<i32> = to_drawn_texel(floor(in.clip.xy - present.origin), camera.viewport.xy, present.size);
  let is_hidden: bool = is_helper_hidden(textureLoad(depth_target, texel, 0), in.clip.z);
  let shown: f32 = helper_shown(is_hidden, in.color, in.fade, in.world);

  if (shown <= 0.0) {
    discard;
  }

  return vec4<f32>(helper_colour(in.color), shown);
}

// Atlas of helper icons (`HelperIconAtlas`): cells of `HELPER_ICON_CELL` pixels with white pictures outlined in black.
@group(2) @binding(0) var helper_icon_atlas: texture_2d<f32>;
@group(2) @binding(1) var helper_icon_sampler: sampler;

// Side of an icon in window pixels, at any distance, and side of an atlas cell in pixels.
const HELPER_ICON_SIZE: f32 = 40.0;
const HELPER_ICON_CELL: f32 = 64.0;

struct HelperIconVarying {
  @builtin(position) clip: vec4<f32>,
  // Atlas coordinate.
  @location(0) uv: vec2<f32>,
  @location(1) @interpolate(flat) color: vec4<f32>,
  @location(2) @interpolate(flat) fade: vec2<f32>,
  @location(3) @interpolate(flat) world: vec3<f32>,
  // Position in the viewport's pixels and depth of the icon's point, which hide the icon as a whole.
  @location(4) @interpolate(flat) point: vec2<f32>,
  @location(5) @interpolate(flat) depth: f32,
};

// Emits an icon's square, `HELPER_ICON_SIZE` window pixels wide, collapsed behind the eye.
@vertex
fn vs_helper_icon(
  @builtin(vertex_index) index: u32,
  @location(0) position: vec3<f32>,
  @location(1) icon: u32,
  @location(2) color: vec4<f32>,
  @location(3) fade: vec2<f32>,
) -> HelperIconVarying {
  var corners: array<vec2<f32>, 6> = array<vec2<f32>, 6>(
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
  );
  let center: vec4<f32> = camera.motion_current * vec4<f32>(position, 1.0);
  let corner: vec2<f32> = corners[index];
  let atlas: vec2<f32> = vec2<f32>(textureDimensions(helper_icon_atlas));
  let columns: u32 = u32(atlas.x / HELPER_ICON_CELL);
  let cell: vec2<f32> = vec2<f32>(f32(icon % columns), f32(icon / columns));
  var out: HelperIconVarying;

  if (center.w <= 0.0) {
    out.clip = vec4<f32>(0.0, 0.0, 0.0, 1.0);

    return out;
  }

  let ndc: vec2<f32> = center.xy / center.w;

  out.clip = vec4<f32>(center.xy + corner * HELPER_ICON_SIZE / present.size * center.w, center.z, center.w);
  // The atlas's `y` grows down and the view's grows up.
  out.uv = (cell + corner * vec2<f32>(0.5, -0.5) + 0.5) * HELPER_ICON_CELL / atlas;
  out.color = color;
  out.fade = fade;
  out.world = position;
  out.point = (ndc * vec2<f32>(0.5, -0.5) + 0.5) * present.size;
  out.depth = center.z / center.w;

  return out;
}

// Drawn texels tested on each side of an icon's point. The farthest depth is used, so the edge of a pole that moves
// over the point with the frame's jitter does not make the icon flicker.
const HELPER_ICON_REACH: i32 = 1;

// Draws a helper's icon tinted in its kind's colour with a dark outline, hidden as a whole by the scene in front of its
// point.
@fragment
fn fs_helper_icon(in: HelperIconVarying) -> @location(0) vec4<f32> {
  let last: vec2<i32> = vec2<i32>(camera.viewport.xy) - 1;
  let center: vec2<i32> = to_drawn_texel(floor(in.point), camera.viewport.xy, present.size);
  var offsets: array<vec2<i32>, 5> = array<vec2<i32>, 5>(
    vec2<i32>(0, 0), vec2<i32>(HELPER_ICON_REACH, 0), vec2<i32>(-HELPER_ICON_REACH, 0),
    vec2<i32>(0, HELPER_ICON_REACH), vec2<i32>(0, -HELPER_ICON_REACH),
  );
  var farthest: f32 = 1.0;

  for (var at: i32 = 0; at < 5; at += 1) {
    // Depth is reversed, so the farthest is the smallest.
    farthest = min(farthest, textureLoad(depth_target, clamp(center + offsets[at], vec2<i32>(0), last), 0));
  }

  let shown: f32 = helper_shown(is_helper_hidden(farthest, in.depth), in.color, in.fade, in.world);
  let picture: vec4<f32> = textureSample(helper_icon_atlas, helper_icon_sampler, in.uv);

  if (shown * picture.a <= 0.0) {
    discard;
  }

  return vec4<f32>(picture.rgb * helper_colour(in.color), picture.a * shown);
}

struct SunVarying {
  @builtin(position) clip: vec4<f32>,
  // Position in the disc's square, from -1 to 1.
  @location(0) corner: vec2<f32>,
  @location(1) @interpolate(flat) color: vec3<f32>,
};

// Emits the sun disc's square, `sun.w` CSS pixels in radius and coloured `sun.rgb`, collapsed behind the camera.
@vertex
fn vs_sun(@builtin(vertex_index) index: u32, @location(0) sun: vec4<f32>) -> SunVarying {
  var corners: array<vec2<f32>, 6> = array<vec2<f32>, 6>(
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
    vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
  );
  let rotation: mat3x3<f32> = transpose(mat3x3<f32>(camera.view[0].xyz, camera.view[1].xyz, camera.view[2].xyz));
  let toward: vec3<f32> = normalize(rotation * lighting.to_sun.xyz);
  var clip: vec4<f32> = camera.motion_current * vec4<f32>(camera.position.xyz + toward * SUN_REACH, 1.0);
  let corner: vec2<f32> = corners[index];
  var out: SunVarying;

  clip = vec4<f32>(clip.xy + corner * sun.w * present.scale / present.size * clip.w, 0.0, clip.w);
  out.clip = select(vec4<f32>(0.0), clip, clip.w > 0.0);
  out.corner = corner;
  out.color = sun.rgb;

  return out;
}

@fragment
fn fs_sun(in: SunVarying) -> @location(0) vec4<f32> {
  if (length(in.corner) > 1.0) {
    discard;
  }

  return vec4<f32>(in.color, 1.0);
}
