use crate::alloc::staged_piece::StagedPiece;

/// A lane's elements where they were staged, in order, split where a page ended.
#[derive(Clone, Debug, Default)]
pub struct StagedLane {
  pub pieces: Vec<StagedPiece>,
  /// Elements in all pieces.
  pub count: u32,
}
