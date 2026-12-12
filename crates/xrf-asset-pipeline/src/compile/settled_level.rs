use crate::compile::settled_unit::SettledUnit;
use crate::rule::AssetRefusal;

/// What a compile made of one level: each of its parts settled, in order, and what its build left out of the scene.
pub(crate) struct SettledLevel<'a> {
  pub(crate) units: Vec<SettledUnit<'a>>,
  pub(crate) incomplete: Vec<AssetRefusal>,
}
