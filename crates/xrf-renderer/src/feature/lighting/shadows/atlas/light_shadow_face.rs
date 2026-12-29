use xrf_math::glam::Vec3;
use xrf_renderer_contract::CameraView;
use xrf_visual::LightKind;

use crate::feature::lighting::shadows::atlas::shadow_tile::ShadowTile;
use crate::feature::scene::drawable::drawable_kinds::DrawableKinds;
use crate::frame::time_slicing::time_slice_turn::TimeSliceTurn;
use crate::lighting::lamp::light_basis::LightBasis;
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

impl LightShadowFace {
  /// Least change of a spot's direction, along any axis, that draws its shadow again.
  const LEAST_TURN: f32 = 1e-4;

  /// Returns whether its light, of `kind` and now at `basis`, was carried away from where the face looks from, or is a
  /// spot that turned. The faces of a point light look along the world's axes, however it turns.
  pub(crate) fn is_left_behind(&self, kind: LightKind, basis: &LightBasis) -> bool {
    let has_turned = || {
      let direction: Vec3 = -self.view.view.row(2).truncate();

      !direction.abs_diff_eq(basis.direction, Self::LEAST_TURN)
    };

    self.view.position != basis.position || (kind == LightKind::Spot && has_turned())
  }
}
