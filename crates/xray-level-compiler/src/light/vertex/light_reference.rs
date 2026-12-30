use crate::light::point::light_color::LightColor;
use crate::light::vertex::light_tree_color::LightTreeColor;

/// Light of a placement's vertices, with its tree's scale and bias.
#[derive(Clone, Debug, PartialEq)]
pub struct LightReference {
  pub colors: Vec<LightColor>,
  pub scale: LightTreeColor,
  pub bias: LightTreeColor,
}
