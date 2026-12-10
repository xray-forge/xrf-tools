use crate::camera::camera_view::CameraView;
use crate::feature::lighting::shadows::atlas::shadow_tile::ShadowTile;
use crate::feature::scene::drawable::drawable_kinds::DrawableKinds;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::scene::level::level_time::LevelTime;

/// One face of a light's shadow: its square of the atlas, the camera it is drawn through, and what the scene held
/// when it was last drawn, none before it is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightShadowFace {
  pub tile: ShadowTile,
  pub view: CameraView,
  pub drawn: Option<usize>,
  /// What the scene held when its static tile was last drawn, none before it was or since it went stale.
  pub drawn_static: Option<usize>,
  /// Level time of the last draw.
  pub drawn_at: LevelTime,
  /// Its turn at the draws it wants.
  pub turn: TimeSliceTurn,
  /// The drawable kinds whose casters were drawn into it, which its light casting another set draws it again.
  pub casting: DrawableKinds,
}
