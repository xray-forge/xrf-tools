use crate::pack::buffer::visual_index_fault::VisualIndexFault;

/// Run of a mesh's indices that one draw reads, checked before it reaches a GPU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisualIndexWindow {
  /// First index, on a triangle.
  pub offset: u32,
  /// Number of indices, in whole triangles.
  pub count: u32,
}

impl VisualIndexWindow {
  /// Indices per triangle.
  const TRIANGLE: u32 = 3;

  /// Creates a window from one of the engine's slide windows.
  pub const fn of_triangles(offset: u32, triangles: u16) -> Self {
    Self {
      count: triangles as u32 * Self::TRIANGLE,
      offset,
    }
  }

  /// Creates a window over every whole triangle of a mesh of `index_count` indices.
  pub const fn whole(index_count: u32) -> Self {
    Self {
      count: index_count / Self::TRIANGLE * Self::TRIANGLE,
      offset: 0,
    }
  }

  /// Checks that the window starts on a triangle and lies within `available` indices.
  ///
  /// # Errors
  ///
  /// Returns an error when it does not.
  pub const fn check(self, available: u32) -> Result<(), VisualIndexFault> {
    if !self.offset.is_multiple_of(Self::TRIANGLE) {
      return Err(VisualIndexFault::Misaligned { offset: self.offset });
    }

    // Added in 64 bits, so a window from a damaged file cannot wrap back inside.
    if self.offset as u64 + self.count as u64 > available as u64 {
      return Err(VisualIndexFault::Outside {
        available,
        count: self.count,
        offset: self.offset,
      });
    }

    Ok(())
  }

  /// Returns the window's first index in a buffer where the mesh's indices start at `base`.
  ///
  /// # Errors
  ///
  /// Returns an error when the sum leaves 32 bits.
  pub const fn start_at(self, base: u32) -> Result<u32, VisualIndexFault> {
    match base.checked_add(self.offset) {
      Some(start) => Ok(start),
      None => Err(VisualIndexFault::Unaddressable {
        base,
        offset: self.offset,
      }),
    }
  }

  /// Returns the window's slice of a mesh's indices after checking its bounds and the vertices it names.
  pub(crate) fn select(self, indices: &[u32], vertex_count: u32) -> Result<&[u32], VisualIndexFault> {
    self.check(u32::try_from(indices.len()).unwrap_or(u32::MAX))?;

    let selected: &[u32] = &indices[self.offset as usize..(self.offset + self.count) as usize];

    Self::check_vertices(selected, vertex_count)?;

    Ok(selected)
  }

  /// Checks that every index is below `vertex_count`.
  ///
  /// # Errors
  ///
  /// Returns an error naming the first index that is not.
  pub fn check_vertices<T: Copy + Into<u32>>(indices: &[T], vertex_count: u32) -> Result<(), VisualIndexFault> {
    match indices
      .iter()
      .copied()
      .map(T::into)
      .find(|index| *index >= vertex_count)
    {
      Some(index) => Err(VisualIndexFault::Stray { index, vertex_count }),
      None => Ok(()),
    }
  }
}
