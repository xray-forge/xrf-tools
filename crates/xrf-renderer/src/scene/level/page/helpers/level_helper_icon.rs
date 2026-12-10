use xrf_math::glam::Vec3;
use xrf_renderer_contract::RenderHelperIcon;

/// One icon a helped object stands, as a scene keeps it: where it stands, renderer space, and its picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LevelHelperIcon {
  pub center: Vec3,
  pub icon: RenderHelperIcon,
}
