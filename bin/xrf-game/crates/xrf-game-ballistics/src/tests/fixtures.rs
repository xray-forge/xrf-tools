use std::time::Duration;

use xray_gamemtl::GameMtlFile;
use xray_level::{LevelCformFace, LevelCformGeometry};
use xrf_collections::BTreeMap;
use xrf_game_contract::{Shot, ShotAim};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_world::RandomStreams;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsLevel, PhysicsWorld};

use crate::config::ballistics_config::BallisticsConfig;
use crate::config::bullet_material::BulletMaterial;
use crate::config::bullet_materials::BulletMaterials;
use crate::flight::bullet::Bullet;
use crate::hit::bullet_hit::BulletHit;
use crate::system::ballistics::Ballistics;
use crate::system::ballistics_context::BallisticsContext;
use crate::target::body_part::BodyPart;
use crate::target::body_ray_hit::BodyRayHit;
use crate::target::body_sweep_hit::BodySweepHit;
use crate::target::bullet_target::BulletTarget;
use crate::target::bullet_targets::BulletTargets;

/// Stone that no round pierces or ricochets off.
pub(crate) const STONE: u16 = 1;

/// Bush that every round passes.
pub(crate) const BUSH: u16 = 2;

/// Planks that a piercing of 0.2 goes through.
pub(crate) const PLANK: u16 = 3;

/// Ground that no round pierces but rounds may ricochet off.
pub(crate) const GROUND: u16 = 4;

/// Level of quads, each wound to face its front as X-Ray winds faces.
#[derive(Default)]
pub(crate) struct Level {
  vertices: Vec<Vector3d<f32>>,
  faces: Vec<LevelCformFace>,
}

impl Level {
  /// Adds ground 40 m across at `y = 0`, centred on the origin, with its underside a metre down, as a level's box
  /// reaches below its ground.
  pub(crate) fn with_ground(mut self) -> Self {
    for (y, normal) in [(0.0, Vec3::Y), (-1.0, Vec3::NEG_Y)] {
      self.add_quad(
        [
          Vec3::new(-20.0, y, -20.0),
          Vec3::new(20.0, y, -20.0),
          Vec3::new(20.0, y, 20.0),
          Vec3::new(-20.0, y, 20.0),
        ],
        normal,
        GROUND,
      );
    }

    self
  }

  /// Adds a wall of `material` across the way at `x`, 3 m high, facing the origin.
  pub(crate) fn with_wall(mut self, x: f32, material: u16) -> Self {
    self.add_quad(
      [
        Vec3::new(x, 0.0, -5.0),
        Vec3::new(x, 0.0, 5.0),
        Vec3::new(x, 3.0, 5.0),
        Vec3::new(x, 3.0, -5.0),
      ],
      Vec3::NEG_X,
      material,
    );
    self
  }

  /// Adds a ditch along `z` at the origin, whose sides rise at `angle` radians.
  pub(crate) fn with_ditch(mut self, angle: f32) -> Self {
    for side in [-1.0, 1.0] {
      let (rise, run): (f32, f32) = angle.sin_cos();
      let edge: Vec3 = Vec3::new(side * run, rise, 0.0) * 5.0;

      self.add_quad(
        [
          Vec3::Z * -5.0,
          Vec3::Z * 5.0,
          edge + Vec3::Z * 5.0,
          edge - Vec3::Z * 5.0,
        ],
        Vec3::new(-side * rise, run, 0.0),
        GROUND,
      );
    }

    self
  }

  pub(crate) fn build(&self) -> PhysicsWorld {
    let geometry: LevelCformGeometry =
      LevelCformGeometry::new(self.vertices.clone(), self.faces.clone()).expect("a valid level");
    let level: PhysicsLevel =
      PhysicsLevel::of_cform(&geometry, &GameMtlFile::new(Vec::new(), Vec::new())).expect("the level");

    PhysicsWorld::with_level(&level).expect("a world")
  }

  /// Adds a quad of `corners`, in order around it, facing `normal`, of `material`.
  fn add_quad(&mut self, corners: [Vec3; 4], normal: Vec3, material: u16) {
    let base: u32 = u32::try_from(self.vertices.len()).expect("a small level");
    let is_facing: bool = (corners[1] - corners[0]).cross(corners[2] - corners[0]).dot(normal) > 0.0;

    self.vertices.extend(corners.map(|corner| Vector3d {
      x: corner.x,
      y: corner.y,
      z: corner.z,
    }));

    for [a, b, c] in [[0, 1, 2], [0, 2, 3]] {
      self.faces.push(LevelCformFace {
        vertices: if is_facing {
          [base + a, base + b, base + c]
        } else {
          [base + a, base + c, base + b]
        },
        material,
        is_shadow_suppressed: false,
        is_wallmark_suppressed: false,
        sector: 0,
      });
    }
  }
}

/// Creates the test materials.
pub(crate) fn materials() -> BulletMaterials {
  let material = |shoot_factor: f32, is_ricochet_blocked: bool| BulletMaterial {
    shoot_factor,
    density_factor: 0.0,
    is_ricochet_blocked,
  };

  BulletMaterials::new(BTreeMap::from([
    (STONE, material(1.0, true)),
    (BUSH, material(0.0, true)),
    (PLANK, material(0.2, true)),
    (GROUND, material(1.0, false)),
  ]))
}

/// Creates an undispersed rifle round from a metre above the origin along `direction`: 900 m/s, power 0.5, impulse 100,
/// range 500 m, piercing 0.5.
pub(crate) fn shot(direction: Vec3) -> Shot {
  Shot {
    weapon: ObjectId::new(2, 0).expect("an id"),
    shooter: ObjectId::new(1, 0).expect("an id"),
    ammo: EntityName::new("ammo_test"),
    aim: ShotAim {
      origin: Vec3::new(0.0, 1.0, 0.0),
      direction: direction.normalize(),
    },
    dispersion: 0.0,
    speed: 900.0,
    power: 0.5,
    impulse: 100.0,
    range: 500.0,
    armor_piercing: 0.5,
    hit_probability: 1.0,
    pellets: 1,
    is_ricochet_allowed: true,
  }
}

/// Body of one sphere, its bone 0, of a material.
pub(crate) struct SphereBody {
  pub(crate) object: ObjectId,
  pub(crate) center: Vec3,
  pub(crate) radius: f32,
  pub(crate) material: u16,
}

/// Bodies of one sphere each, hit where a ray enters them.
#[derive(Default)]
pub(crate) struct SphereBodies(pub(crate) Vec<SphereBody>);

impl BulletTargets for SphereBodies {
  fn cast_ray(&self, start: Vec3, line: Vec3, skipped: Option<ObjectId>) -> Vec<BodyRayHit> {
    let length: f32 = line.length();
    let direction: Vec3 = line / length;

    self
      .0
      .iter()
      .filter(|body| Some(body.object) != skipped)
      .filter_map(|body| {
        let offset: Vec3 = start - body.center;
        let along: f32 = offset.dot(direction);
        let discriminant: f32 = along * along - (offset.length_squared() - body.radius * body.radius);
        let distance: f32 = -along - discriminant.sqrt();

        (discriminant >= 0.0 && (0.0..length).contains(&distance)).then_some(BodyRayHit {
          target: BulletTarget {
            object: body.object,
            bone: 0,
          },
          distance,
          material: body.material,
          center: body.center,
        })
      })
      .collect()
  }

  fn sweep_sphere(&self, start: Vec3, radius: f32, motion: Vec3, skipped: Option<ObjectId>) -> Option<BodySweepHit> {
    let grown: Self = Self(
      self
        .0
        .iter()
        .map(|body| SphereBody {
          radius: body.radius + radius,
          ..*body
        })
        .collect(),
    );

    grown
      .cast_ray(start, motion, skipped)
      .iter()
      .map(|hit| BodySweepHit {
        distance: hit.distance,
        normal: (start + motion.normalize() * hit.distance - hit.center).normalize(),
      })
      .min_by(|hit, other| hit.distance.total_cmp(&other.distance))
  }

  fn list_parts(&self, _: Vec3, _: f32, skipped: Option<ObjectId>) -> Vec<BodyPart> {
    self
      .0
      .iter()
      .filter(|body| Some(body.object) != skipped)
      .map(|body| BodyPart {
        target: BulletTarget {
          object: body.object,
          bone: 0,
        },
        center: body.center,
      })
      .collect()
  }
}

/// Bullets flying through a level and its bodies at 60 steps a second.
pub(crate) struct Scene {
  config: BallisticsConfig,
  materials: BulletMaterials,
  bullets: Vec<Bullet>,
  pub(crate) physics: PhysicsWorld,
  pub(crate) bodies: SphereBodies,
  pub(crate) player: Option<ObjectId>,
  pub(crate) time: LoopTime,
  pub(crate) hits: Vec<BulletHit>,
  shots: Vec<Shot>,
  random: RandomStreams,
}

impl Scene {
  pub(crate) fn new(physics: PhysicsWorld) -> Self {
    Self {
      config: BallisticsConfig::default(),
      materials: materials(),
      bullets: Vec::new(),
      physics,
      bodies: SphereBodies::default(),
      player: None,
      time: LoopTime::new(Duration::from_micros(16_667)),
      hits: Vec::new(),
      shots: Vec::new(),
      random: RandomStreams::new(7),
    }
  }

  /// Adds `body` to the level.
  pub(crate) fn stand(&mut self, body: SphereBody) -> &mut Self {
    self.bodies.0.push(body);
    self
  }

  /// Queues `shot` for the next step.
  pub(crate) fn fire(&mut self, shot: Shot) -> &mut Self {
    self.shots.push(shot);
    self
  }

  /// Adds `bullets` to those in flight.
  pub(crate) fn add_bullets(&mut self, bullets: Vec<Bullet>) -> &mut Self {
    self.bullets.extend(bullets);
    self
  }

  /// Runs `steps` steps.
  pub(crate) fn run(&mut self, steps: u32) -> &mut Self {
    for _ in 0..steps {
      let shots: Vec<Shot> = std::mem::take(&mut self.shots);

      Ballistics::step(
        &self.time,
        BallisticsContext {
          config: &self.config,
          materials: &self.materials,
          bullets: &mut self.bullets,
          random: &mut self.random,
          shots: &shots,
          physics: &self.physics,
          targets: &self.bodies,
          player: self.player,
          hits: &mut self.hits,
        },
      )
      .expect("a step");
      self.time.tick += 1;
    }

    self
  }

  /// Returns the bullets in flight.
  pub(crate) fn get_bullets(&self) -> &[Bullet] {
    &self.bullets
  }
}
