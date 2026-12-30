use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::CameraView;

use crate::scene::texture::streaming::texture_footprint::TextureFootprint;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;

/// View the streamer keeps textures sharp for, in every direction, so turning never loads a mip.
///
/// Reflections and shadows add no views of their own. A reflected ray is longer than the straight one to what it hits,
/// and a shadow map's texels are coarser than a pixel wherever `TextureCache::MIN_STREAMED_SIZE` does not already serve
/// them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextureStreamingView {
  eye: Vec3,
  /// Metres a pixel spans at the eye, and the least it widens by each metre away, which is at the frame's corners.
  pixel: f32,
  spread: f32,
}

impl TextureStreamingView {
  /// Metres the eye may move before what it shows is measured again.
  const MOVE: f32 = 1.0;
  /// Metres the eye may move, past `MOVE`, before a mip loaded for it is needed. A sprint covers three while a mip
  /// loads and is bound.
  const LOAD_MARGIN: f32 = 5.0;
  /// Metres past which a mip is let go. It is farther than `LOAD_MARGIN`, so a walk back does not load it again.
  const KEEP_MARGIN: f32 = 10.0;
  /// Least distance of a surface from the eye, in metres; nothing of a level is seen from closer.
  const NEAREST: f32 = 0.3;
  /// Relative change of a lens or size below which a view counts as the same.
  const LENS_TOLERANCE: f32 = 0.01;

  /// Returns the view through `camera` on a target `height` pixels high, with its textures read at `bias` mips.
  pub(crate) fn new(camera: &CameraView, height: u32, bias: f32) -> Self {
    let scale: f32 = bias.exp2() / height.max(1) as f32;
    let tangents: Vec2 = camera.get_lens_tangents();

    Self {
      eye: camera.position,
      pixel: camera.get_orthographic_extent().map_or(0.0, |extent| extent.y) * scale,
      // A pixel off the axis is farther than its depth and turned from the eye, each by the angle's cosine.
      spread: 2.0 * tangents.y * scale / (1.0 + tangents.length_squared()),
    }
  }

  /// Returns whether what `measured` showed still serves this view.
  pub(crate) fn is_served_by(&self, measured: &Self) -> bool {
    let is_alike = |one: f32, other: f32| (one - other).abs() <= other.abs() * Self::LENS_TOLERANCE;

    self.eye.distance_squared(measured.eye) < Self::MOVE * Self::MOVE
      && is_alike(self.pixel, measured.pixel)
      && is_alike(self.spread, measured.spread)
  }

  /// Returns the smallest footprint of a pixel on a texture repeated once a coordinate across what `bounds` holds.
  pub(crate) fn measure(&self, bounds: &TextureStreamingBounds) -> TextureFootprint {
    let distance: f32 = self.eye.distance(bounds.sphere.truncate()) - bounds.sphere.w;
    let get_footprint =
      |margin: f32| bounds.uv_density * (self.pixel + self.spread * (distance - margin).max(Self::NEAREST));

    TextureFootprint {
      load: get_footprint(Self::LOAD_MARGIN),
      keep: get_footprint(Self::KEEP_MARGIN),
    }
  }
}
