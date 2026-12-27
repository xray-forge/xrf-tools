/// Band of a face that a frame draws or lights: a run of its `PARTS`, from the first not yet done.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReflectionProbeBand {
  pub first: u32,
  pub parts: u32,
}

impl ReflectionProbeBand {
  /// Equal column parts a face is cut into.
  pub(crate) const PARTS: u32 = 16;
  /// Every part of a face.
  pub(crate) const WHOLE: Self = Self {
    first: 0,
    parts: Self::PARTS,
  };

  /// Returns band `step` of a face cut into `steps` bands, as even as its parts allow.
  pub(crate) fn of_step(step: u32, steps: u32) -> Self {
    let first: u32 = step * Self::PARTS / steps;

    Self {
      first,
      parts: (step + 1) * Self::PARTS / steps - first,
    }
  }

  /// Returns the region it covers of a face `size` texels across: every row of its columns. Bands are columns because
  /// a side face's cost lies along its horizon, and a band of rows there drew 0.5 of the face's cost in one frame.
  pub(crate) fn get_region(self, size: u32) -> [u32; 4] {
    let first: u32 = self.first * size / Self::PARTS;
    let last: u32 = (self.first + self.parts).min(Self::PARTS) * size / Self::PARTS;

    [first, 0, last - first, size]
  }
}
