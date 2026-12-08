use xrf_chunk::XrayBytes;
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::data::geometry::ogf_fvf::OgfFvf;
use crate::data::geometry::ogf_texture_coordinates::OgfTextureCoordinates;

/// One vertex of a static visual, laid out as its flexible vertex format declares.
#[derive(Clone, Debug, PartialEq)]
pub struct OgfStaticVertex {
  pub position: Vector3d,
  pub normal: Option<Vector3d>,
  pub point_size: Option<f32>,
  /// Packed `D3DCOLOR`, as stored.
  pub diffuse: Option<u32>,
  pub specular: Option<u32>,
  /// Each texture coordinate set, as many floats as the format declares for it.
  pub texture_coordinates: OgfTextureCoordinates,
}

impl OgfStaticVertex {
  /// Read one vertex out of a slice exactly [`OgfFvf::get_stride`] long.
  pub(crate) fn read_from_slice(vertex: &[u8], format: &OgfFvf) -> Self {
    let mut cursor: &[u8] = vertex;

    Self {
      position: Self::take_vector(&mut cursor),
      normal: format.has_normal.then(|| Self::take_vector(&mut cursor)),
      point_size: format
        .has_point_size
        .then(|| XrayBytes::read_f32(Self::take(&mut cursor))),
      diffuse: format.has_diffuse.then(|| XrayBytes::read_u32(Self::take(&mut cursor))),
      specular: format
        .has_specular
        .then(|| XrayBytes::read_u32(Self::take(&mut cursor))),
      texture_coordinates: Self::take_texture_coordinates(&mut cursor, format),
    }
  }

  /// Writes the vertex into a slot [`OgfFvf::get_stride`] long, laid out as `format` declares, the inverse of
  /// [`Self::read_from_slice`].
  ///
  /// # Errors
  ///
  /// Returns an error when the vertex does not hold what `format` declares: a field it lacks or carries beyond it, or a
  /// texture coordinate set of another size.
  pub(crate) fn write_to_slice(&self, vertex: &mut [u8], format: &OgfFvf) -> XrfResult {
    let is_laid_out: bool = format.has_normal == self.normal.is_some()
      && format.has_point_size == self.point_size.is_some()
      && format.has_diffuse == self.diffuse.is_some()
      && format.has_specular == self.specular.is_some()
      && self
        .texture_coordinates
        .list_set_sizes()
        .eq(format.texture_coordinate_sizes.iter().copied());

    if !is_laid_out {
      return Err(XrfError::invalid(format!(
        "A static vertex does not hold what vertex format {:#x} declares",
        format.raw
      )));
    }

    let mut cursor: &mut [u8] = vertex;

    Self::put_vector(&mut cursor, &self.position);

    if let Some(normal) = &self.normal {
      Self::put_vector(&mut cursor, normal);
    }

    if let Some(point_size) = self.point_size {
      XrayBytes::write_f32(Self::take_mut(&mut cursor), point_size);
    }

    for color in [self.diffuse, self.specular].into_iter().flatten() {
      XrayBytes::write_u32(Self::take_mut(&mut cursor), color);
    }

    for value in self.texture_coordinates.get_values() {
      XrayBytes::write_f32(Self::take_mut(&mut cursor), *value);
    }

    Ok(())
  }

  fn put_vector(cursor: &mut &mut [u8], vector: &Vector3d) {
    XrayBytes::write_f32(Self::take_mut(cursor), vector.x);
    XrayBytes::write_f32(Self::take_mut(cursor), vector.y);
    XrayBytes::write_f32(Self::take_mut(cursor), vector.z);
  }

  /// The next four bytes to fill, advancing past them.
  fn take_mut<'a>(cursor: &mut &'a mut [u8]) -> &'a mut [u8] {
    let (word, rest): (&'a mut [u8], &'a mut [u8]) = std::mem::take(cursor).split_at_mut(4);

    *cursor = rest;

    word
  }

  fn take_texture_coordinates(cursor: &mut &[u8], format: &OgfFvf) -> OgfTextureCoordinates {
    let mut coordinates: OgfTextureCoordinates = OgfTextureCoordinates::default();

    for size in &format.texture_coordinate_sizes {
      for value in coordinates.push_set(*size) {
        *value = XrayBytes::read_f32(Self::take(cursor));
      }
    }

    coordinates
  }

  fn take_vector(cursor: &mut &[u8]) -> Vector3d {
    Vector3d::new(
      XrayBytes::read_f32(Self::take(cursor)),
      XrayBytes::read_f32(Self::take(cursor)),
      XrayBytes::read_f32(Self::take(cursor)),
    )
  }

  /// The next four bytes, advancing past them.
  fn take<'a>(cursor: &mut &'a [u8]) -> &'a [u8] {
    let (word, rest): (&[u8], &[u8]) = cursor.split_at(4);

    *cursor = rest;

    word
  }
}
