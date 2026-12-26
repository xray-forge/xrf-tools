use std::f32::consts::PI;

use xrf_math::glam;
use xrf_math::glam::{Mat4, Vec3, Vec4Swizzles};

use crate::data::domain::particle_domain::ParticleDomain;
use crate::simulation::domain::engine_vector::EngineVector;
use crate::simulation::domain::particle_plane_inverse_basis::ParticlePlaneInverseBasis;
use crate::simulation::domain::particle_random::ParticleRandom;
use crate::simulation::domain::particle_volume_kind::ParticleVolumeKind;

/// `pDomain`: a region particles are generated in or tested against, with its fields as the file stores them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ParticleVolume {
  pub kind: ParticleVolumeKind,
  pub p1: Vec3,
  pub p2: Vec3,
  pub u: Vec3,
  pub v: Vec3,
  pub radius1: f32,
  pub radius2: f32,
  pub radius1_sqr: f32,
  pub radius2_sqr: f32,
}

impl ParticleVolume {
  /// Returns whether a point is inside, `Within`. A kind with no inside returns false, and a blob decides by chance.
  pub(crate) fn is_within(&self, position: Vec3, random: &mut ParticleRandom) -> bool {
    match self.kind {
      ParticleVolumeKind::Box => {
        !(position.x < self.p1.x
          || position.x > self.p2.x
          || position.y < self.p1.y
          || position.y > self.p2.y
          || position.z < self.p1.z
          || position.z > self.p2.z)
      }
      ParticleVolumeKind::Plane => position.dot(self.p2) >= -self.radius1,
      ParticleVolumeKind::Sphere => {
        let distance_sqr: f32 = (position - self.p1).length_squared();

        distance_sqr <= self.radius1_sqr && distance_sqr >= self.radius2_sqr
      }
      ParticleVolumeKind::Cylinder | ParticleVolumeKind::Cone => {
        let offset: Vec3 = position - self.p1;
        let along: f32 = self.p2.dot(offset) * self.radius2_sqr;

        if !(0.0..=1.0).contains(&along) {
          return false;
        }

        let radial_sqr: f32 = (offset - self.p2 * along).length_squared();

        if self.kind == ParticleVolumeKind::Cone {
          radial_sqr <= (along * self.radius1) * (along * self.radius1)
            && radial_sqr >= (along * self.radius2) * (along * self.radius2)
        } else {
          radial_sqr <= self.radius1_sqr && radial_sqr >= self.radius2 * self.radius2
        }
      }
      ParticleVolumeKind::Blob => {
        let offset: Vec3 = position - self.p1;
        let density: f32 = (offset.length_squared() * self.radius2_sqr).exp() * self.radius2;

        random.next_fraction() < density
      }
      ParticleVolumeKind::Point
      | ParticleVolumeKind::Line
      | ParticleVolumeKind::Triangle
      | ParticleVolumeKind::Disc
      | ParticleVolumeKind::Rectangle
      | ParticleVolumeKind::Unknown(_) => false,
    }
  }

  /// Returns a random point inside, `Generate`.
  pub(crate) fn generate(&self, random: &mut ParticleRandom) -> Vec3 {
    match self.kind {
      ParticleVolumeKind::Point => self.p1,
      ParticleVolumeKind::Line => self.p1 + self.p2 * random.next_fraction(),
      ParticleVolumeKind::Box => {
        let x: f32 = self.p1.x + (self.p2.x - self.p1.x) * random.next_fraction();
        let y: f32 = self.p1.y + (self.p2.y - self.p1.y) * random.next_fraction();
        let z: f32 = self.p1.z + (self.p2.z - self.p1.z) * random.next_fraction();

        Vec3::new(x, y, z)
      }
      ParticleVolumeKind::Triangle => {
        let r1: f32 = random.next_fraction();
        let r2: f32 = random.next_fraction();

        if r1 + r2 < 1.0 {
          self.p1 + self.u * r1 + self.v * r2
        } else {
          self.p1 + self.u * (1.0 - r1) + self.v * (1.0 - r2)
        }
      }
      ParticleVolumeKind::Rectangle => {
        let along_u: f32 = random.next_fraction();

        self.p1 + self.u * along_u + self.v * random.next_fraction()
      }
      ParticleVolumeKind::Plane => self.p1,
      ParticleVolumeKind::Sphere => {
        let x: f32 = random.next_fraction();
        let y: f32 = random.next_fraction();
        let z: f32 = random.next_fraction();
        let direction: Vec3 = (Vec3::new(x, y, z) - Vec3::splat(0.5)).normalize_safe();

        if self.radius1 == self.radius2 {
          self.p1 + direction * self.radius1
        } else {
          self.p1 + direction * (self.radius2 + random.next_fraction() * (self.radius1 - self.radius2))
        }
      }
      ParticleVolumeKind::Cylinder | ParticleVolumeKind::Cone => {
        let along: f32 = random.next_fraction();
        let theta: f32 = random.next_fraction() * 2.0 * PI;
        let radius: f32 = self.radius2 + random.next_fraction() * (self.radius1 - self.radius2);
        let mut x: f32 = radius * theta.cos();
        let mut y: f32 = radius * theta.sin();

        if self.kind == ParticleVolumeKind::Cone {
          x *= along;
          y *= along;
        }

        self.p1 + self.p2 * along + self.u * x + self.v * y
      }
      ParticleVolumeKind::Blob => {
        let x: f32 = self.p1.x + random.next_normal(self.radius1);
        let y: f32 = self.p1.y + random.next_normal(self.radius1);
        let z: f32 = self.p1.z + random.next_normal(self.radius1);

        Vec3::new(x, y, z)
      }
      ParticleVolumeKind::Disc => {
        let theta: f32 = random.next_fraction() * 2.0 * PI;
        let radius: f32 = self.radius2 + random.next_fraction() * (self.radius1 - self.radius2);

        self.p1 + self.u * (radius * theta.cos()) + self.v * (radius * theta.sin())
      }
      ParticleVolumeKind::Unknown(_) => Vec3::ZERO,
    }
  }

  /// Returns the rows giving a point's `u` and `v` coordinates in a rectangle's or triangle's plane, `s1` and `s2`.
  pub(crate) fn get_plane_inverse_basis(&self) -> ParticlePlaneInverseBasis {
    let (u, v) = (self.u, self.v);
    let wx: f32 = u.y * v.z - u.z * v.y;
    let wy: f32 = u.z * v.x - u.x * v.z;
    let wz: f32 = u.x * v.y - u.y * v.x;
    let det: f32 =
      1.0 / (wz * u.x * v.y - wz * u.y * v.x - u.z * wx * v.y - u.x * v.z * wy + v.z * wx * u.y + u.z * v.x * wy);

    ParticlePlaneInverseBasis {
      s1: Vec3::new(v.y * wz - v.z * wy, v.z * wx - v.x * wz, v.x * wy - v.y * wx) * det,
      s2: Vec3::new(u.y * wz - u.z * wy, u.z * wx - u.x * wz, u.x * wy - u.y * wx) * -det,
    }
  }

  /// Sets this to the source volume placed by a matrix, `transform`. A box takes the bounds of its turned corners
  /// (`Fbox::xform`).
  pub(crate) fn transform_from(&mut self, source: &Self, matrix: &Mat4) {
    match self.kind {
      ParticleVolumeKind::Box => {
        let extent: Vec3 = source.p2 - source.p1;
        let edges: [Vec3; 3] = [
          matrix.x_axis.xyz() * extent.x,
          matrix.y_axis.xyz() * extent.y,
          matrix.z_axis.xyz() * extent.z,
        ];
        let mut min: Vec3 = matrix.transform_point3(source.p1);
        let mut max: Vec3 = min;

        for edge in edges {
          for axis in 0..3 {
            if edge[axis] < 0.0 {
              min[axis] += edge[axis];
            } else {
              max[axis] += edge[axis];
            }
          }
        }

        self.p1 = min;
        self.p2 = max;
      }
      ParticleVolumeKind::Plane => {
        self.p1 = matrix.transform_point3(source.p1);
        self.p2 = matrix.transform_vector3(source.p2);
        self.radius1 = -self.p1.dot(self.p2);
      }
      ParticleVolumeKind::Sphere | ParticleVolumeKind::Blob | ParticleVolumeKind::Point => {
        self.p1 = matrix.transform_point3(source.p1);
      }
      ParticleVolumeKind::Line => {
        self.p1 = matrix.transform_point3(source.p1);
        self.p2 = matrix.transform_vector3(source.p2);
      }
      ParticleVolumeKind::Cylinder
      | ParticleVolumeKind::Cone
      | ParticleVolumeKind::Rectangle
      | ParticleVolumeKind::Triangle
      | ParticleVolumeKind::Disc => {
        self.p1 = matrix.transform_point3(source.p1);
        self.p2 = matrix.transform_vector3(source.p2);
        self.u = matrix.transform_vector3(source.u);
        self.v = matrix.transform_vector3(source.v);
      }
      ParticleVolumeKind::Unknown(_) => {}
    }
  }

  /// Places the source as [`Self::transform_from`] does without the matrix's translation, for a volume of directions:
  /// `transform_dir`.
  pub(crate) fn transform_direction_from(&mut self, source: &Self, matrix: &Mat4) {
    let mut turning: Mat4 = *matrix;

    turning.w_axis = glam::Vec4::W;

    self.transform_from(source, &turning);
  }
}

impl From<&ParticleDomain> for ParticleVolume {
  fn from(domain: &ParticleDomain) -> Self {
    Self {
      kind: ParticleVolumeKind::from(domain.domain_type),
      p1: Vec3::from(&domain.coordinates.p1),
      p2: Vec3::from(&domain.coordinates.p2),
      u: Vec3::from(&domain.basis.u),
      v: Vec3::from(&domain.basis.v),
      radius1: domain.radius1,
      radius2: domain.radius2,
      radius1_sqr: domain.radius1_sqr,
      radius2_sqr: domain.radius2_sqr,
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::{Mat4, Vec3};

  use super::ParticleVolume;
  use crate::simulation::domain::particle_random::ParticleRandom;
  use crate::simulation::domain::particle_volume_kind::ParticleVolumeKind;

  fn volume(kind: ParticleVolumeKind) -> ParticleVolume {
    ParticleVolume {
      kind,
      p1: Vec3::ZERO,
      p2: Vec3::ZERO,
      u: Vec3::ZERO,
      v: Vec3::ZERO,
      radius1: 0.0,
      radius2: 0.0,
      radius1_sqr: 0.0,
      radius2_sqr: 0.0,
    }
  }

  #[test]
  fn generates_a_box_point_from_three_draws() {
    let mut random: ParticleRandom = ParticleRandom::new(1);
    let mut cube: ParticleVolume = volume(ParticleVolumeKind::Box);

    cube.p1 = Vec3::new(-1.0, 0.0, 2.0);
    cube.p2 = Vec3::new(1.0, 4.0, 3.0);

    // Draws 41, 18467 and 6334 out of 32767.
    let point: Vec3 = cube.generate(&mut random);

    assert_eq!(point.x, -1.0 + 2.0 * (41.0 / 32_767.0));
    assert_eq!(point.y, 4.0 * (18_467.0 / 32_767.0));
    assert_eq!(point.z, 2.0 + 6_334.0 / 32_767.0);
  }

  #[test]
  fn tests_a_hollow_sphere_by_both_radii() {
    let mut random: ParticleRandom = ParticleRandom::new(1);
    let mut shell: ParticleVolume = volume(ParticleVolumeKind::Sphere);

    shell.radius1_sqr = 4.0;
    shell.radius2_sqr = 1.0;

    assert!(shell.is_within(Vec3::new(1.5, 0.0, 0.0), &mut random));
    assert!(!shell.is_within(Vec3::new(0.5, 0.0, 0.0), &mut random));
    assert!(!shell.is_within(Vec3::new(2.5, 0.0, 0.0), &mut random));
  }

  #[test]
  fn takes_the_bounds_of_a_turned_box() {
    let mut cube: ParticleVolume = volume(ParticleVolumeKind::Box);

    cube.p1 = Vec3::new(0.0, 0.0, 0.0);
    cube.p2 = Vec3::new(2.0, 1.0, 1.0);

    let source: ParticleVolume = cube.clone();
    let quarter_turn: Mat4 = Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2);

    cube.transform_from(
      &source,
      &(Mat4::from_translation(Vec3::new(10.0, 0.0, 0.0)) * quarter_turn),
    );

    assert!((cube.p1 - Vec3::new(10.0, 0.0, -2.0)).length() < 1e-5);
    assert!((cube.p2 - Vec3::new(11.0, 1.0, 0.0)).length() < 1e-5);
  }

  #[test]
  fn moves_only_a_point_of_a_sphere() {
    let mut ball: ParticleVolume = volume(ParticleVolumeKind::Sphere);

    ball.radius1 = 3.0;

    let source: ParticleVolume = ball.clone();

    ball.transform_direction_from(&source, &Mat4::from_translation(Vec3::new(5.0, 0.0, 0.0)));

    assert_eq!(ball.p1, Vec3::ZERO);
    assert_eq!(ball.radius1, 3.0);
  }
}
