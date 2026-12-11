use crate::ppe_color::PpeColor;

/// One colour parameter an effect carries, under the name an author knows it by, such as `base color`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PpeNamedColor<'a> {
  pub name: &'static str,
  pub color: &'a PpeColor,
}
