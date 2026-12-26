use xrf_math::glam::Vec3;

/// Thunder of a strike: the bolt's section, its position in engine space, and its distance from the view.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StrikeThunder {
  pub bolt: String,
  pub position: Vec3,
  pub distance: f32,
}
