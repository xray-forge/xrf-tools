use xray_ogf::OgfVertexLink;

/// Bones followed by a point and their weights, read from the links of an exported vertex.
///
/// `CExportSkeleton` pads a vertex to the widest layout of its child by repeating the first bone, with its whole
/// weight, none, or a rounding sliver. Summing the weights of each bone and dropping empty ones undoes that, so a point
/// reads alike in every child. The weights are the normalised strongest four of `st_VertexWB::prepare_weights`, not the
/// authored ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BoneInfluences {
  /// Bones and weights by ascending bone, then unused slots.
  influences: [(u16, f32); Self::CAPACITY],
  count: u8,
}

impl BoneInfluences {
  /// Most bones of a vertex, as in the widest skin layout.
  pub(crate) const CAPACITY: usize = 4;

  /// Influences of a static vertex, which follows no bone.
  pub(crate) const NONE: Self = Self {
    influences: [(0, 0.0); Self::CAPACITY],
    count: 0,
  };

  /// Summed weight at or below which a bone is padding.
  const NEGLIGIBLE_WEIGHT: f32 = 1e-6;

  /// Weight difference of one point between children of different layouts.
  ///
  /// The export derives the last link's weight from the others, so the difference is rounding.
  const WEIGHT_TOLERANCE: f32 = 1e-4;

  /// Returns the influences of `links`, padding undone.
  pub(crate) fn of_links(links: &[OgfVertexLink]) -> Self {
    let mut summed: [(u16, f32); Self::CAPACITY] = [(0, 0.0); Self::CAPACITY];
    let mut count: usize = 0;

    for link in links.iter().take(Self::CAPACITY) {
      match summed[..count].iter_mut().find(|(bone, _)| *bone == link.bone) {
        Some((_, weight)) => *weight += link.weight,
        None => {
          summed[count] = (link.bone, link.weight);
          count += 1;
        }
      }
    }

    let summed: &[(u16, f32)] = &summed[..count];
    let mut influences: Self = Self {
      influences: [(0, 0.0); Self::CAPACITY],
      count: 0,
    };

    for influence in summed.iter().filter(|(_, weight)| *weight > Self::NEGLIGIBLE_WEIGHT) {
      influences.influences[influences.len()] = *influence;
      influences.count += 1;
    }

    // Only a malformed vertex leaves every weight negligible, so its strongest bone is kept.
    if influences.count == 0
      && let Some(strongest) = summed.iter().max_by(|first, second| first.1.total_cmp(&second.1))
    {
      influences.influences[0] = *strongest;
      influences.count = 1;
    }

    let count: usize = influences.len();

    influences.influences[..count].sort_by_key(|(bone, _)| *bone);
    influences
  }

  /// Returns the influences of a point following `bone` alone.
  #[cfg(test)]
  pub(crate) fn of_bone(bone: u16) -> Self {
    Self::of_links(&[OgfVertexLink { bone, weight: 1.0 }])
  }

  /// Returns each bone and its weight, by ascending bone.
  pub(crate) fn iter(&self) -> impl Iterator<Item = (u16, f32)> + '_ {
    self.influences[..self.len()].iter().copied()
  }

  /// Returns the bones padded with `u32::MAX`, part of the key of a welded point.
  pub(crate) fn get_bone_key(&self) -> [u32; Self::CAPACITY] {
    std::array::from_fn(|index| {
      self.influences[..self.len()]
        .get(index)
        .map_or(u32::MAX, |(bone, _)| u32::from(*bone))
    })
  }

  /// Returns whether `other` follows the same bones with the same weights, within the rounding of two link layouts.
  pub(crate) fn is_alike(&self, other: &Self) -> bool {
    self.count == other.count
      && self
        .iter()
        .zip(other.iter())
        .all(|((bone, weight), (other_bone, other_weight))| {
          bone == other_bone && (weight - other_weight).abs() <= Self::WEIGHT_TOLERANCE
        })
  }

  fn len(&self) -> usize {
    usize::from(self.count)
  }
}
