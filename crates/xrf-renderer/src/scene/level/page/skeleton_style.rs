/// How an overlay set's skeleton is drawn: its colour, its width in CSS pixels and whether depth tests it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SkeletonStyle {
  pub color: [f32; 3],
  pub width: f32,
  pub is_depth_tested: bool,
}
