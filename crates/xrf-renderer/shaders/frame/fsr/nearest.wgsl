#import "frame/fsr/common"

// Depth and motion of the drawn frame, for the reconstruction and the input preparation.

@group(0) @binding(1) var depth_target: texture_depth_2d;
@group(0) @binding(2) var motion_target: texture_2d<f32>;

// `LoadInputMotionVector`: returns the renderer's motion negated, since FSR's points from this frame to the last.
fn load_fsr_motion(position: vec2<f32>) -> vec2<f32> {
  return -textureLoad(motion_target, clamped_texel(position, fsr.render_size), 0).xy;
}

fn load_depth(position: vec2<f32>) -> f32 {
  return textureLoad(depth_target, clamped_texel(position, fsr.render_size), 0);
}

// Nearest depth around a texel, the texel it was found at, and the farthest depth met while searching.
struct DepthExtents {
  nearest: f32,
  at: vec2<f32>,
  farthest: f32,
};

// `FindDepthExtents` for reversed depth, where the nearest of the nine is the greatest. As in AMD's source, the
// farthest is updated only when a nearer one is found.
fn find_depth_extents(position: vec2<f32>) -> DepthExtents {
  let centre: f32 = load_depth(position);
  var extents: DepthExtents = DepthExtents(centre, position, centre);

  for (var index: i32 = 1; index < 9; index++) {
    let sample: vec2<f32> = position + NEAREST_ORDER[index];
    let sampled: f32 = load_depth(sample);

    if (is_on_screen(sample, fsr.render_size) && sampled > extents.nearest) {
      extents = DepthExtents(sampled, sample, min(extents.farthest, sampled));
    }
  }

  return extents;
}
