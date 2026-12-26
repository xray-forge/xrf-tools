use crate::ppe_color::PpeColor;

/// Colour parameter of an effect with its display name, such as `base color`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PpeNamedColor<'a> {
  pub name: &'static str,
  pub color: &'a PpeColor,
}
