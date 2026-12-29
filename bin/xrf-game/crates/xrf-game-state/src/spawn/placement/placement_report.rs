/// What did not fit a spawn of the placements that definitions add to it, a line for each.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct PlacementReport {
  /// Placements on a level that the spawn lacks, which are left out.
  pub left_out: Vec<String>,
  /// Placements with the key or the story id of another object, which no new game starts with.
  pub refused: Vec<String>,
}
