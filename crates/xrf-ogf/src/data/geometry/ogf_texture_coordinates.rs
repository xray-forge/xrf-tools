use std::fmt;

/// The texture coordinate sets of one static vertex, held inline as [`super::OgfVertexLinks`] holds a skinned vertex's
/// links: a static visual's vertices number in the thousands, and a set on the heap each would make the read 5 times as
/// long.
///
/// Room for what a Direct3D flexible vertex format can declare, eight sets of one to four floats.
#[derive(Clone, Copy, Default)]
pub struct OgfTextureCoordinates {
  /// Every set's floats back to back.
  values: [f32; Self::MAXIMUM_SETS * Self::MAXIMUM_SET_SIZE],
  sizes: [u8; Self::MAXIMUM_SETS],
  count: u8,
  length: u8,
}

impl OgfTextureCoordinates {
  /// Sets a vertex can carry, `D3DFVF_TEX8`.
  pub const MAXIMUM_SETS: usize = 8;
  /// Floats one set can hold, `D3DFVF_TEXTURE_FORMAT4`.
  pub const MAXIMUM_SET_SIZE: usize = 4;

  /// The sets of `sets`, in order.
  ///
  /// # Panics
  ///
  /// When `sets` holds more than [`Self::MAXIMUM_SETS`] sets, or a set more than [`Self::MAXIMUM_SET_SIZE`] floats,
  /// which no vertex format declares.
  pub fn from_sets(sets: &[&[f32]]) -> Self {
    let mut coordinates: Self = Self::default();

    for set in sets {
      coordinates.push_set(set.len()).copy_from_slice(set);
    }

    coordinates
  }

  /// Appends a set of `size` floats, zeroed, and returns it to fill.
  ///
  /// # Panics
  ///
  /// When the vertex already carries [`Self::MAXIMUM_SETS`] sets, or `size` is over [`Self::MAXIMUM_SET_SIZE`].
  pub fn push_set(&mut self, size: usize) -> &mut [f32] {
    assert!(
      usize::from(self.count) < Self::MAXIMUM_SETS,
      "A vertex carries at most {} texture coordinate sets",
      Self::MAXIMUM_SETS
    );
    assert!(
      size <= Self::MAXIMUM_SET_SIZE,
      "A texture coordinate set holds at most {} floats, got {size}",
      Self::MAXIMUM_SET_SIZE
    );

    let start: usize = usize::from(self.length);

    self.sizes[usize::from(self.count)] = size as u8;
    self.count += 1;
    self.length += size as u8;

    &mut self.values[start..start + size]
  }

  /// Every set's floats back to back, as a vertex stores them.
  pub fn get_values(&self) -> &[f32] {
    &self.values[..usize::from(self.length)]
  }

  /// Each set in order.
  pub fn list_sets(&self) -> impl Iterator<Item = &[f32]> {
    let mut rest: &[f32] = self.get_values();

    self.sizes[..usize::from(self.count)].iter().map(move |size| {
      let (set, after): (&[f32], &[f32]) = rest.split_at(usize::from(*size));

      rest = after;

      set
    })
  }

  /// Floats each set holds, in order.
  pub fn list_set_sizes(&self) -> impl Iterator<Item = usize> {
    self.sizes[..usize::from(self.count)]
      .iter()
      .map(|size| usize::from(*size))
  }
}

/// Equal when the sets held are, whatever the unused room contains.
impl PartialEq for OgfTextureCoordinates {
  fn eq(&self, other: &Self) -> bool {
    self.sizes[..usize::from(self.count)] == other.sizes[..usize::from(other.count)]
      && self.get_values() == other.get_values()
  }
}

/// The sets held, as a list.
impl fmt::Debug for OgfTextureCoordinates {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter.debug_list().entries(self.list_sets()).finish()
  }
}

#[cfg(test)]
mod tests {
  use super::OgfTextureCoordinates;

  #[test]
  fn holds_sets_of_each_size_in_order() {
    let coordinates: OgfTextureCoordinates =
      OgfTextureCoordinates::from_sets(&[&[0.25, 0.75], &[1.0], &[1.0, 2.0, 3.0, 4.0]]);

    assert_eq!(
      coordinates.list_sets().collect::<Vec<&[f32]>>(),
      [&[0.25, 0.75][..], &[1.0], &[1.0, 2.0, 3.0, 4.0]]
    );
    assert_eq!(coordinates.list_set_sizes().collect::<Vec<usize>>(), [2, 1, 4]);
    assert_eq!(coordinates.get_values(), [0.25, 0.75, 1.0, 1.0, 2.0, 3.0, 4.0]);
  }

  #[test]
  fn compares_the_sets_alone() {
    let mut reused: OgfTextureCoordinates = OgfTextureCoordinates::from_sets(&[&[9.0, 9.0, 9.0]]);

    reused = OgfTextureCoordinates {
      count: 0,
      length: 0,
      ..reused
    };
    reused.push_set(2).copy_from_slice(&[0.5, 0.5]);

    assert_eq!(reused, OgfTextureCoordinates::from_sets(&[&[0.5, 0.5]]));
    assert_ne!(
      OgfTextureCoordinates::from_sets(&[&[0.5, 0.5]]),
      OgfTextureCoordinates::from_sets(&[&[0.5], &[0.5]])
    );
  }

  #[test]
  #[should_panic(expected = "at most 8 texture coordinate sets")]
  fn refuses_a_ninth_set() {
    OgfTextureCoordinates::from_sets(&[&[0.0][..]; 9]);
  }
}
