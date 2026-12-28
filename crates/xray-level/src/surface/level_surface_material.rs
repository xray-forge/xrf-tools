use xrf_collections::BTreeMap;

/// Area one shader table entry covers on each game material, and the area with no collision face under it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelSurfaceMaterial {
  /// Area of the entry's triangles, in square metres.
  pub area: f64,
  /// Part of [`Self::area`] on no collision face, such as grass, foliage or props without collision, in square metres.
  pub uncovered_area: f64,
  /// Area on each game material's faces, in square metres, by the material's `gamemtl.xr` id.
  pub materials: BTreeMap<u16, f64>,
}

impl LevelSurfaceMaterial {
  /// Adds a triangle of `area` lying on `material`, or on no collision face.
  pub(crate) fn add(&mut self, area: f64, material: Option<u16>) {
    self.area += area;

    match material {
      Some(material) => *self.materials.entry(material).or_default() += area,
      None => self.uncovered_area += area,
    }
  }

  /// Adds another tally of the same entry to this one.
  pub(crate) fn merge(&mut self, other: Self) {
    self.area += other.area;
    self.uncovered_area += other.uncovered_area;

    for (material, area) in other.materials {
      *self.materials.entry(material).or_default() += area;
    }
  }
}
