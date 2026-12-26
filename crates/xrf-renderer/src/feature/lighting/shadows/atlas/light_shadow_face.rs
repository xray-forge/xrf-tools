use xrf_renderer_contract::CameraView;

use crate::feature::lighting::shadows::atlas::shadow_tile::ShadowTile;
use crate::feature::scene::drawable::drawable_kinds::DrawableKinds;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::scene::level::level_time::LevelTime;

/// One face of a light's shadow: its square of the atlas, its camera, and the scene contents at its last draw, `None`
/// before the first.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LightShadowFace {
  pub tile: ShadowTile,
  pub view: CameraView,
  pub drawn: Option<usize>,
  /// Scene contents when its static tile was last drawn; `None` before that or once it is stale.
  pub drawn_static: Option<usize>,
  /// Level time of the last draw.
  pub drawn_at: LevelTime,
  /// Turn of the face at the draws it wants.
  pub turn: TimeSliceTurn,
  /// Drawable kinds drawn into it; it is drawn again when its light casts another set.
  pub casting: DrawableKinds,
}
