use crate::scale::relation_level::RelationLevel;

/// Regard of one for another, in that direction alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Relation<'a> {
  pub value: f32,
  pub level: &'a RelationLevel,
}
