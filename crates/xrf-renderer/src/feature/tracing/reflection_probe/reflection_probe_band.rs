/// Band of a face being redrawn: as many of its `PARTS` as the scheduler granted this frame, from the first not yet
/// drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReflectionProbeBand {
  pub first: u32,
  pub parts: u32,
}

impl ReflectionProbeBand {
  /// Equal column parts a redrawn face is cut into.
  pub(crate) const PARTS: u32 = 16;

  /// Returns the region it covers of a face `drawn` texels across: every row of its columns. Bands are columns because
  /// a side face's cost lies along its horizon, and a band of rows there drew 0.5 of the face's cost in one frame.
  pub(crate) fn get_region(self, drawn: u32) -> [u32; 4] {
    let first: u32 = self.first * drawn / Self::PARTS;
    let last: u32 = (self.first + self.parts).min(Self::PARTS) * drawn / Self::PARTS;

    [first, 0, last - first, drawn]
  }
}
