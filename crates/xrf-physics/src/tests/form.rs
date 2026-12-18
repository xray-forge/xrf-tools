use xrf_gamemtl::{GameMtlFile, GameMtlMaterial};
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

use crate::level::physics_level::PhysicsLevel;
use crate::world::physics_world::PhysicsWorld;

/// Collision form built quad by quad, with faces wound clockwise from the front as in X-Ray.
#[derive(Default)]
pub(crate) struct Form {
  vertices: Vec<Vector3d<f32>>,
  faces: Vec<LevelCformFace>,
  material: u16,
}

impl Form {
  /// Solid material absent from the test library, so the level keeps its faces.
  pub(crate) const SOLID: u16 = 0;

  /// Passable material, like bushes.
  pub(crate) const BUSH: u16 = 7;

  /// Passable material the character still collides with.
  pub(crate) const ACTOR_OBSTACLE: u16 = 8;

  /// Passable liquid, like a pond's surface.
  pub(crate) const WATER: u16 = 10;

  /// Passable material that harms, like an anomaly's field.
  pub(crate) const ACID: u16 = 11;

  /// Makes the quads added next of `material`.
  pub(crate) fn made_of(&mut self, material: u16) -> &mut Self {
    self.material = material;
    self
  }

  /// A wall 3 m high across the way at `x`, facing the origin.
  pub(crate) fn add_wall(&mut self, x: f32) -> &mut Self {
    self.add_quad(
      [
        Vec3::new(x, 0.0, -5.0),
        Vec3::new(x, 0.0, 5.0),
        Vec3::new(x, 3.0, 5.0),
        Vec3::new(x, 3.0, -5.0),
      ],
      Vec3::NEG_X,
    )
  }

  /// Adds the quad of `corners`, in order around it, facing `normal`.
  pub(crate) fn add_quad(&mut self, corners: [Vec3; 4], normal: Vec3) -> &mut Self {
    let base: u32 = u32::try_from(self.vertices.len()).expect("a small form");
    let is_counter_clockwise: bool = (corners[1] - corners[0]).cross(corners[2] - corners[0]).dot(normal) > 0.0;

    self.vertices.extend(corners.map(|corner| Vector3d {
      x: corner.x,
      y: corner.y,
      z: corner.z,
    }));

    for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
      // Clockwise seen from the front.
      let vertices: [u32; 3] = if is_counter_clockwise {
        [base + a, base + c, base + b]
      } else {
        [base + a, base + b, base + c]
      };

      self.faces.push(LevelCformFace {
        vertices,
        material: self.material,
        is_shadow_suppressed: false,
        is_wallmark_suppressed: false,
        sector: 0,
      });
    }

    self
  }

  /// A floor at `y = 0` 40 m across, centred on the origin.
  pub(crate) fn add_floor(&mut self) -> &mut Self {
    self.add_quad(
      [
        Vec3::new(-20.0, 0.0, -20.0),
        Vec3::new(20.0, 0.0, -20.0),
        Vec3::new(20.0, 0.0, 20.0),
        Vec3::new(-20.0, 0.0, 20.0),
      ],
      Vec3::Y,
    )
  }

  /// A platform `height` high from `x = 2` on, its top and its front wall facing the origin.
  pub(crate) fn add_platform(&mut self, height: f32) -> &mut Self {
    self
      .add_quad(
        [
          Vec3::new(2.0, height, -5.0),
          Vec3::new(12.0, height, -5.0),
          Vec3::new(12.0, height, 5.0),
          Vec3::new(2.0, height, 5.0),
        ],
        Vec3::Y,
      )
      .add_quad(
        [
          Vec3::new(2.0, 0.0, -5.0),
          Vec3::new(2.0, 0.0, 5.0),
          Vec3::new(2.0, height, 5.0),
          Vec3::new(2.0, height, -5.0),
        ],
        Vec3::NEG_X,
      )
  }

  /// Builds a world of the form, its materials flagged as their names say.
  pub(crate) fn build(&self) -> PhysicsWorld {
    let geometry: LevelCformGeometry =
      LevelCformGeometry::new(self.vertices.clone(), self.faces.clone()).expect("a valid form");

    PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &Self::create_materials()).expect("the level"))
      .expect("a world")
  }

  /// The test library: every material named on the form but [`Self::SOLID`], flagged as its name says.
  pub(crate) fn create_materials() -> GameMtlFile {
    let material = |id: u16, flags: u32| GameMtlMaterial {
      flags,
      ..GameMtlMaterial::new(u32::from(id), format!("material_{id}"))
    };
    GameMtlFile::new(
      vec![
        material(Self::BUSH, GameMtlMaterial::FLAG_PASSABLE),
        material(
          Self::ACTOR_OBSTACLE,
          GameMtlMaterial::FLAG_PASSABLE | GameMtlMaterial::FLAG_ACTOR_OBSTACLE,
        ),
        material(
          Self::WATER,
          GameMtlMaterial::FLAG_PASSABLE | GameMtlMaterial::FLAG_LIQUID,
        ),
        material(
          Self::ACID,
          GameMtlMaterial::FLAG_PASSABLE | GameMtlMaterial::FLAG_INJURIOUS,
        ),
      ],
      Vec::new(),
    )
  }
}
