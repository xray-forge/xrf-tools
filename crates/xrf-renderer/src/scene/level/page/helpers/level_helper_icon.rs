use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderHelperIcon;

/// Icon of a helped object: its position in renderer space and its picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LevelHelperIcon {
  pub center: Vec3,
  pub icon: RenderHelperIcon,
}
