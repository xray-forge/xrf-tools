use xray_level::LevelVertexLayout;

/// Attributes that a sector's vertices carry.
///
/// The hemisphere term is the normal's fourth byte, and the low bytes of the base coordinate are the fourth bytes of
/// the tangent and binormal, so each is present only with its direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SectorAttributes {
  pub normals: bool,
  pub tangents: bool,
  pub binormals: bool,
  pub uvs: bool,
  pub lightmap_uvs: bool,
  /// Vertex `D3DCOLOR`: baked light, with sun occlusion in the fourth byte.
  pub colors: bool,
}

impl SectorAttributes {
  /// Returns every attribute a level vertex can carry.
  pub const fn all() -> Self {
    Self {
      binormals: true,
      colors: true,
      lightmap_uvs: true,
      normals: true,
      tangents: true,
      uvs: true,
    }
  }

  /// Returns the attributes of one vertex declaration.
  pub const fn of(layout: &LevelVertexLayout) -> Self {
    Self {
      binormals: layout.get_binormal_offset().is_some(),
      colors: layout.get_color_offset().is_some(),
      lightmap_uvs: layout.get_lightmap_coordinate_offset().is_some(),
      normals: layout.get_normal_offset().is_some(),
      tangents: layout.get_tangent_offset().is_some(),
      uvs: layout.get_texture_coordinate_offset().is_some(),
    }
  }

  /// Adds the attributes of another vertex declaration.
  pub fn widen(&mut self, layout: &LevelVertexLayout) {
    let carried: Self = Self::of(layout);

    self.binormals |= carried.binormals;
    self.colors |= carried.colors;
    self.lightmap_uvs |= carried.lightmap_uvs;
    self.normals |= carried.normals;
    self.tangents |= carried.tangents;
    self.uvs |= carried.uvs;
  }

  /// Returns the attributes that both carry.
  #[must_use]
  pub const fn intersect(self, other: Self) -> Self {
    Self {
      binormals: self.binormals && other.binormals,
      colors: self.colors && other.colors,
      lightmap_uvs: self.lightmap_uvs && other.lightmap_uvs,
      normals: self.normals && other.normals,
      tangents: self.tangents && other.tangents,
      uvs: self.uvs && other.uvs,
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::data::sector::sector_attributes::SectorAttributes;

  #[test]
  fn keeps_only_what_both_the_sector_and_the_caller_carry() {
    let carried: SectorAttributes = SectorAttributes {
      lightmap_uvs: true,
      normals: true,
      tangents: true,
      ..SectorAttributes::default()
    };
    let wanted: SectorAttributes = SectorAttributes {
      normals: true,
      tangents: true,
      uvs: true,
      ..SectorAttributes::default()
    };

    assert_eq!(
      carried.intersect(wanted),
      SectorAttributes {
        normals: true,
        tangents: true,
        ..SectorAttributes::default()
      },
      "a caller cannot ask for what the sector does not carry, nor a sector send what nothing draws"
    );
  }

  #[test]
  fn wanting_everything_leaves_what_the_sector_carries_untouched() {
    let carried: SectorAttributes = SectorAttributes {
      lightmap_uvs: true,
      normals: true,
      ..SectorAttributes::default()
    };

    assert_eq!(carried.intersect(SectorAttributes::all()), carried);
  }
}
