use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3};
use xrf_renderer_contract::{CameraView, EngineSpace, RenderRect};

/// Height of the camera and its near plane above the area's top, in metres, so nothing at the top is clipped.
const EYE_LIFT: f32 = 1.0;

/// Tile of a level map: the map pixels it fills and the area drawn for it, with a margin on each side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapTile {
  /// Rectangle the tile fills, in map pixels from the map's top left corner.
  pub placed: RenderRect,
  /// Extra map pixels drawn beyond each side of `placed` and cut off on assembly.
  pub margin: u32,
  /// Supersampling factor on each side.
  pub supersampling: u32,
  /// Drawn area in engine space, margin included: minimum and maximum `x`, then `z`.
  pub min_x: f32,
  pub max_x: f32,
  pub min_z: f32,
  pub max_z: f32,
  /// Lowest and highest drawn heights, engine `y`.
  pub bottom: f32,
  pub top: f32,
  /// Whether grass is drawn over the tile.
  pub is_grassed: bool,
}

impl MapTile {
  /// Returns the drawn width and height in pixels, margin and supersampling included.
  pub fn get_drawn_size(&self) -> (u32, u32) {
    (
      (self.placed.width + 2 * self.margin) * self.supersampling,
      (self.placed.height + 2 * self.margin) * self.supersampling,
    )
  }

  /// Returns the view straight down onto the area, in renderer space, with engine `+x` right and engine `+z` up as in
  /// `CDemoRecord`.
  pub fn get_view(&self) -> CameraView {
    let center: Vec3 = EngineSpace::mirror(Vec3::new(
      f32::midpoint(self.min_x, self.max_x),
      self.top + EYE_LIFT,
      f32::midpoint(self.min_z, self.max_z),
    ));
    let up: Vec3 = EngineSpace::mirror(Vec3::Z);
    let view: Mat4 = glam::camera::rh::view::look_to_mat4(center, Vec3::NEG_Y, up);
    let (half_width, half_height): (f32, f32) = ((self.max_x - self.min_x) * 0.5, (self.max_z - self.min_z) * 0.5);

    CameraView::new_orthographic(
      center,
      view,
      (half_width, half_height),
      EYE_LIFT,
      EYE_LIFT + (self.top - self.bottom).max(EYE_LIFT),
    )
  }
}
