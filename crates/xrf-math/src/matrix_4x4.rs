use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkFieldReadWrite, ChunkFieldReader, ChunkFieldWriter};
use xrf_error::XrfResult;

use crate::affine_3d::Affine3d;
use crate::vector_3d::Vector3d;

/// Full `Fmatrix`, row major, stored as the engine copies it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Matrix4x4 {
  pub values: [f32; Self::ELEMENTS],
}

impl Matrix4x4 {
  /// Number of elements.
  pub const ELEMENTS: usize = 16;

  /// Size in bytes.
  pub const SERIALIZED_SIZE: u64 = (Self::ELEMENTS * size_of::<f32>()) as u64;

  /// Fourth column of an affine transform: `_14_`, `_24_`, `_34_` and `_44_`.
  pub const AFFINE_COLUMN: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

  pub const IDENTITY: Self = Self {
    values: [
      1.0, 0.0, 0.0, 0.0, //
      0.0, 1.0, 0.0, 0.0, //
      0.0, 0.0, 1.0, 0.0, //
      0.0, 0.0, 0.0, 1.0,
    ],
  };

  /// Creates a translation, as `Fmatrix::translate`.
  pub fn from_translation(translation: &Vector3d) -> Self {
    Self::from(&Affine3d {
      translation: *translation,
      ..Affine3d::IDENTITY
    })
  }

  /// Creates a scale along each axis, as `Fmatrix::scale`.
  pub fn from_scale(scale: &Vector3d) -> Self {
    Self::from(&Affine3d {
      x_axis: Vector3d::new(scale.x, 0.0, 0.0),
      y_axis: Vector3d::new(0.0, scale.y, 0.0),
      z_axis: Vector3d::new(0.0, 0.0, scale.z),
      translation: Vector3d::ZERO,
    })
  }

  /// Returns the three axis rows and the translation, dropping the fourth column.
  pub const fn to_affine(self) -> Affine3d {
    let values: &[f32; Self::ELEMENTS] = &self.values;

    Affine3d {
      x_axis: Vector3d::new(values[0], values[1], values[2]),
      y_axis: Vector3d::new(values[4], values[5], values[6]),
      z_axis: Vector3d::new(values[8], values[9], values[10]),
      translation: Vector3d::new(values[12], values[13], values[14]),
    }
  }

  /// Returns `_14_`, `_24_`, `_34_` and `_44_`, equal to [`Self::AFFINE_COLUMN`] in an affine transform.
  pub const fn get_fourth_column(&self) -> [f32; 4] {
    [self.values[3], self.values[7], self.values[11], self.values[15]]
  }

  /// Returns the matrix that applies `inner` first and then this one, as `Fmatrix::mul(self, inner)`.
  ///
  /// Each element is summed in the engine's order, so the result is bit-identical, signs of zeros included.
  pub fn multiply(&self, inner: &Self) -> Self {
    let outer: &[f32; Self::ELEMENTS] = &self.values;
    let inner: &[f32; Self::ELEMENTS] = &inner.values;
    let mut values: [f32; Self::ELEMENTS] = [0.0; Self::ELEMENTS];

    for row in 0..4 {
      for column in 0..4 {
        values[row * 4 + column] = outer[column] * inner[row * 4]
          + outer[4 + column] * inner[row * 4 + 1]
          + outer[8 + column] * inner[row * 4 + 2]
          + outer[12 + column] * inner[row * 4 + 3];
      }
    }

    Self { values }
  }

  /// Returns the affine transform that applies `inner` first and then this one, as `Fmatrix::mul_43(self, inner)`.
  ///
  /// Each element is summed in the engine's order. The fourth column is left out of the sums and set to
  /// [`Self::AFFINE_COLUMN`].
  pub fn multiply_affine(&self, inner: &Self) -> Self {
    let outer: &[f32; Self::ELEMENTS] = &self.values;
    let inner: &[f32; Self::ELEMENTS] = &inner.values;
    let mut values: [f32; Self::ELEMENTS] = [0.0; Self::ELEMENTS];

    for row in 0..4 {
      for column in 0..3 {
        let rotated: f32 = outer[column] * inner[row * 4]
          + outer[4 + column] * inner[row * 4 + 1]
          + outer[8 + column] * inner[row * 4 + 2];

        values[row * 4 + column] = if row == 3 {
          rotated + outer[12 + column]
        } else {
          rotated
        };
      }

      values[row * 4 + 3] = Self::AFFINE_COLUMN[row];
    }

    Self { values }
  }

  /// Returns the translation, the fourth row, which the engine reads as `Fmatrix::c`.
  pub const fn get_translation(&self) -> Vector3d {
    Vector3d {
      x: self.values[12],
      y: self.values[13],
      z: self.values[14],
    }
  }

  /// Transforms a point, translation included.
  pub fn transform_point(&self, point: &Vector3d) -> Vector3d {
    let rotated: Vector3d = self.transform_direction(point);

    Vector3d {
      x: rotated.x + self.values[12],
      y: rotated.y + self.values[13],
      z: rotated.z + self.values[14],
    }
  }

  /// Returns the inverse of the affine transform, taking the fourth column as [`Self::AFFINE_COLUMN`], or `None` where
  /// the axes are singular.
  ///
  /// It is solved by cofactors in double precision, so scaled and sheared placements invert too.
  pub fn invert_affine(&self) -> Option<Self> {
    let at = |row: usize, column: usize| f64::from(self.values[row * 4 + column]);
    // Cofactors of the upper 3x3: their transpose over the determinant is the inverse.
    let cofactor = |row: usize, column: usize| {
      let (rows, columns) = ([(row + 1) % 3, (row + 2) % 3], [(column + 1) % 3, (column + 2) % 3]);

      at(rows[0], columns[0]) * at(rows[1], columns[1]) - at(rows[0], columns[1]) * at(rows[1], columns[0])
    };
    let cofactors: [[f64; 3]; 3] = std::array::from_fn(|row| std::array::from_fn(|column| cofactor(row, column)));
    let determinant: f64 = (0..3).map(|column| at(0, column) * cofactors[0][column]).sum();

    if determinant.abs() <= f64::EPSILON {
      return None;
    }

    let mut values: [f32; Self::ELEMENTS] = [0.0; Self::ELEMENTS];

    for row in 0..3 {
      for column in 0..3 {
        values[row * 4 + column] = (cofactors[column][row] / determinant) as f32;
      }
    }

    // The inverse translation is `-c * inverse`, a row vector times rows.
    for column in 0..3 {
      values[12 + column] = (-(0..3)
        .map(|row| at(3, row) * cofactors[column][row] / determinant)
        .sum::<f64>()) as f32;
      values[column * 4 + 3] = Self::AFFINE_COLUMN[column];
    }

    values[15] = Self::AFFINE_COLUMN[3];

    Some(Self { values })
  }

  /// Transforms a direction by the upper three rows, ignoring the translation.
  pub fn transform_direction(&self, direction: &Vector3d) -> Vector3d {
    Vector3d {
      x: direction.x * self.values[0] + direction.y * self.values[4] + direction.z * self.values[8],
      y: direction.x * self.values[1] + direction.y * self.values[5] + direction.z * self.values[9],
      z: direction.x * self.values[2] + direction.y * self.values[6] + direction.z * self.values[10],
    }
  }
}

/// Fills the fourth column with [`Matrix4x4::AFFINE_COLUMN`], as `Fmatrix::setHPB` and `translate` do.
impl From<&Affine3d> for Matrix4x4 {
  fn from(affine: &Affine3d) -> Self {
    let Affine3d {
      x_axis: i,
      y_axis: j,
      z_axis: k,
      translation: c,
    } = affine;

    Self {
      values: [
        i.x, i.y, i.z, 0.0, //
        j.x, j.y, j.z, 0.0, //
        k.x, k.y, k.z, 0.0, //
        c.x, c.y, c.z, 1.0,
      ],
    }
  }
}

/// Stored as sixteen floats, row by row.
impl ChunkFieldReadWrite for Matrix4x4 {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    let mut values: [f32; Self::ELEMENTS] = [0.0; Self::ELEMENTS];

    for value in &mut values {
      *value = reader.read_f32()?;
    }

    Ok(Self { values })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    for value in self.values {
      writer.write_f32(value)?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use crate::matrix_4x4::Matrix4x4;
  use crate::vector_3d::Vector3d;

  fn placed() -> Matrix4x4 {
    Matrix4x4 {
      values: [
        2.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        10.0, 20.0, 30.0, 1.0,
      ],
    }
  }

  #[test]
  fn test_a_point_is_turned_and_then_moved() {
    let placed: Vector3d = placed().transform_point(&Vector3d { x: 1.0, y: 2.0, z: 3.0 });

    assert_eq!(placed.x, 12.0, "doubled, then moved");
    assert_eq!(placed.y, 22.0);
    assert_eq!(placed.z, 33.0);
  }

  #[test]
  fn test_a_direction_is_turned_without_being_moved() {
    let turned: Vector3d = placed().transform_direction(&Vector3d { x: 1.0, y: 0.0, z: 0.0 });

    assert_eq!(turned.x, 2.0);
    assert_eq!(turned.y, 0.0);
    assert_eq!(turned.z, 0.0);
  }

  #[test]
  fn test_a_product_applies_the_inner_matrix_first() {
    use crate::affine_3d::Affine3d;

    let turned: Affine3d = Affine3d::from_heading_pitch_bank(0.4, -0.3, 1.1);
    let point: Vector3d = Vector3d::new(0.5, -2.0, 3.0);
    let moved_after: Matrix4x4 = Matrix4x4::from_translation(&Vector3d::new(10.0, 20.0, 30.0))
      .multiply(&Matrix4x4::from(&turned))
      .multiply(&Matrix4x4::from_scale(&Vector3d::new(2.0, 1.0, 1.0)));
    let expected: Vector3d = turned
      .with_translation(Vector3d::new(10.0, 20.0, 30.0))
      .transform_point(&Vector3d::new(point.x * 2.0, point.y, point.z));

    assert!(moved_after.transform_point(&point).distance(&expected) <= 1e-5);
    assert_eq!(moved_after.get_fourth_column(), Matrix4x4::AFFINE_COLUMN);
    assert_eq!(Matrix4x4::IDENTITY.multiply(&placed()), placed());
    assert_eq!(placed().to_affine().translation, placed().get_translation());
  }

  #[test]
  fn test_a_product_keeps_the_sign_the_engine_sums_a_zero_to() {
    // A negative zero times one, plus positive zeros, sums to a positive zero, as in `Fmatrix::mul`.
    let mut negative_zero: Matrix4x4 = Matrix4x4::IDENTITY;

    negative_zero.values[1] = -0.0;

    let product: Matrix4x4 = Matrix4x4::IDENTITY.multiply(&negative_zero);

    assert!(product.values[1].is_sign_positive());
  }

  #[test]
  fn test_an_affine_product_leaves_the_fourth_column_out() {
    // `mul_43` ignores the fourth column of a projective inner matrix, which `mul` would sum into every row.
    let mut projective: Matrix4x4 = placed();

    projective.values[3] = 5.0;

    let scaled: Matrix4x4 = Matrix4x4::from_scale(&Vector3d::new(1.0, 3.0, 1.0)).multiply_affine(&projective);

    assert_eq!(
      scaled.values,
      [
        2.0, 0.0, 0.0, 0.0, //
        0.0, 3.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        10.0, 60.0, 30.0, 1.0,
      ]
    );
    assert_eq!(
      Matrix4x4::IDENTITY.multiply_affine(&placed()),
      Matrix4x4::IDENTITY.multiply(&placed())
    );
  }

  #[test]
  fn test_an_affine_inverse_takes_a_placed_point_back() {
    use crate::affine_3d::Affine3d;

    let placement: Matrix4x4 = Matrix4x4::from_translation(&Vector3d::new(10.0, 20.0, 30.0))
      .multiply(&Matrix4x4::from(&Affine3d::from_heading_pitch_bank(0.4, -0.3, 1.1)))
      .multiply(&Matrix4x4::from_scale(&Vector3d::new(2.0, 0.5, 1.5)));
    let inverse: Matrix4x4 = placement.invert_affine().expect("an invertible placement");
    let point: Vector3d = Vector3d::new(0.5, -2.0, 3.0);

    assert!(
      inverse
        .transform_point(&placement.transform_point(&point))
        .distance(&point)
        <= 1e-5
    );
    assert_eq!(inverse.get_fourth_column(), Matrix4x4::AFFINE_COLUMN);
    assert_eq!(
      placed().invert_affine().map(|it| it.get_translation()),
      Some(Vector3d::new(-5.0, -20.0, -30.0))
    );
    assert_eq!(
      Matrix4x4::from_scale(&Vector3d::new(1.0, 0.0, 1.0)).invert_affine(),
      None
    );
  }

  #[test]
  fn test_the_translation_is_where_a_point_at_the_origin_lands() {
    let matrix: Matrix4x4 = placed();
    let origin: Vector3d = matrix.transform_point(&Vector3d { x: 0.0, y: 0.0, z: 0.0 });

    assert_eq!(origin, matrix.get_translation());
  }
}
