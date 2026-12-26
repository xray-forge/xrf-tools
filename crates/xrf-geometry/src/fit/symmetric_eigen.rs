use xrf_math::glam::DVec3;

/// Eigen decomposition of a symmetric 3x3 matrix by cyclic Jacobi rotations in double precision, as the SDK's fits take
/// their axes (`_matrix33::Meigen`, `Mgc::OrthogonalPlaneFit`, `ComputeOBB_RAPID`).
///
/// A pair is skipped once its entry is within `f64::EPSILON` of the two diagonal entries it couples, so the point where
/// the rotations stop does not depend on the points' scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SymmetricEigen {
  /// Eigenvalues, unsorted, each at the index of the diagonal entry it settled into.
  pub values: [f64; 3],
  /// Unit eigenvector of each value, at the same index.
  pub vectors: [DVec3; 3],
}

impl SymmetricEigen {
  /// Rotation sweeps, enough for a symmetric 3x3 matrix to settle in double precision.
  const SWEEPS: usize = 32;

  /// Decomposes `matrix`, given by rows; only its symmetric part counts.
  #[must_use]
  pub fn of(mut matrix: [[f64; 3]; 3]) -> Self {
    let mut vectors: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

    for _ in 0..Self::SWEEPS {
      for (p, q) in [(0, 1), (0, 2), (1, 2)] {
        if matrix[p][q].abs() <= f64::EPSILON * (matrix[p][p].abs() + matrix[q][q].abs()) {
          continue;
        }

        let theta: f64 = (matrix[q][q] - matrix[p][p]) / (2.0 * matrix[p][q]);
        let tangent: f64 = theta.signum() / (theta.abs() + theta.mul_add(theta, 1.0).sqrt());
        let cosine: f64 = 1.0 / tangent.mul_add(tangent, 1.0).sqrt();
        let sine: f64 = tangent * cosine;

        for row in &mut matrix {
          let (a, b) = (row[p], row[q]);

          row[p] = cosine * a - sine * b;
          row[q] = sine * a + cosine * b;
        }

        let (row_p, row_q) = (matrix[p], matrix[q]);

        matrix[p] = [0, 1, 2].map(|column| cosine * row_p[column] - sine * row_q[column]);
        matrix[q] = [0, 1, 2].map(|column| sine * row_p[column] + cosine * row_q[column]);

        for vector in &mut vectors {
          let (a, b) = (vector[p], vector[q]);

          vector[p] = cosine * a - sine * b;
          vector[q] = sine * a + cosine * b;
        }
      }
    }

    Self {
      values: [matrix[0][0], matrix[1][1], matrix[2][2]],
      vectors: [0, 1, 2].map(|column| DVec3::new(vectors[0][column], vectors[1][column], vectors[2][column])),
    }
  }

  /// Returns the index of the least eigenvalue by `f64::total_cmp`, the first of equals.
  #[must_use]
  pub fn get_least(&self) -> usize {
    (0..3)
      .min_by(|a, b| self.values[*a].total_cmp(&self.values[*b]))
      .unwrap_or_default()
  }

  /// Returns the index of the greatest eigenvalue by `f64::total_cmp`, the last of equals.
  #[must_use]
  pub fn get_greatest(&self) -> usize {
    (0..3)
      .max_by(|a, b| self.values[*a].total_cmp(&self.values[*b]))
      .unwrap_or_default()
  }
}
