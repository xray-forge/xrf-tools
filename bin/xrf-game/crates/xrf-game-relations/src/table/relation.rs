use crate::scale::relation_level::RelationLevel;
use crate::table::relation_source::RelationSource;

/// How one definition regards another, in that direction alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Relation<'a> {
  pub value: f32,
  pub level: &'a RelationLevel,
  pub source: RelationSource<'a>,
}
