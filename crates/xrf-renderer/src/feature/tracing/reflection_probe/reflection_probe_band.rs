/// A band of a face drawn again: as many of its `PARTS` as the scheduler granted a frame, from the first not yet drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReflectionProbeBand {
  pub first: u32,
  pub parts: u32,
}

impl ReflectionProbeBand {
  /// Equal column parts a face drawn again is cut in.
  pub(crate) const PARTS: u32 = 16;

  /// The region of a face `drawn` texels across it covers: every row of its columns. Columns rather than rows, since a
  /// side face's cost runs along its horizon: the band of rows holding it drew 0.5 of its face's cost in one frame.
  pub(crate) fn get_region(self, drawn: u32) -> [u32; 4] {
    let first: u32 = self.first * drawn / Self::PARTS;
    let last: u32 = (self.first + self.parts).min(Self::PARTS) * drawn / Self::PARTS;

    [first, 0, last - first, drawn]
  }
}
