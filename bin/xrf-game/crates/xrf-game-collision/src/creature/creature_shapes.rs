use serde::Serialize;
use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{CharacterControllerSettings, ObstaclePart, ObstacleShape};

use crate::creature::creature_shape::CreatureShape;

/// The form each creature section stands in for the player to collide with, read once at a new game: X-Ray's AI
/// character (`CPHSimpleCharacter`) sized by the section's first box (`ph_box0_center`, `ph_box0_size`), a capsule
/// the box's narrower width across standing from the box's foot to its top.
#[derive(Debug, Default, Serialize)]
#[serde(transparent)]
pub struct CreatureShapes {
  shapes: HashMap<String, CreatureShape>,
}

impl CreatureShapes {
  /// The key naming the box's centre above the feet.
  const CENTER_KEY: &'static str = "ph_box0_center";

  /// The key naming the box's half sizes.
  const SIZE_KEY: &'static str = "ph_box0_size";

  /// The key naming the body's mass.
  const MASS_KEY: &'static str = "ph_mass";

  /// The key naming the least speed a blast knocks the body down at, which no shipped section holds.
  const KNOCKDOWN_KEY: &'static str = "knockdown_speed";

  /// The key naming how much harder a killing hit moves the body.
  const FATAL_KEY: &'static str = "ph_skel_fatal_impulse_factor";

  /// Least cylinder between the capsule's caps, as `CPHSimpleCharacter::Create` keeps 0.01 m of one.
  const LEAST_CYLINDER: f32 = 0.01;

  /// Reads every section of `system` naming both box keys; a box that reads as no form is counted at info level and
  /// listed at debug, and its section stands as nothing.
  pub fn read(system: &ConfigFile) -> Self {
    let mut issues: ConfigIssues = ConfigIssues::default();
    let mut shapes: HashMap<String, CreatureShape> = HashMap::new();

    for name in system.get_section_names() {
      let Some(mut section) = system
        .read_section(name, &mut issues)
        .filter(|section| section.has(Self::CENTER_KEY) && section.has(Self::SIZE_KEY))
      else {
        continue;
      };

      if let Some(shape) = Self::read_shape(&mut section) {
        shapes.insert(String::from(name), shape);
      }
    }

    log::info!(
      "Collision: {} creature sections stand in a form, {} issues, listed at debug level",
      shapes.len(),
      issues.len()
    );

    for issue in &issues {
      log::debug!("Collision config: {issue}");
    }

    Self { shapes }
  }

  /// Returns the form a creature of `section` stands in; `None` for a section naming no box.
  pub fn find(&self, section: &str) -> Option<&CreatureShape> {
    self.shapes.get(section)
  }

  /// The capsule a box about `center` of half sizes `size` gives, as `CPHSimpleCharacter::Create` sizes it: its radius
  /// the narrower half width, its height the box's.
  pub fn of_box(center: Vec3, size: Vec3) -> ObstaclePart {
    let radius: f32 = size.x.min(size.z);

    ObstaclePart::Capsule {
      center,
      rotation: Quat::IDENTITY,
      half_height: (size.y - radius).max(Self::LEAST_CYLINDER / 2.0),
      radius,
    }
  }

  /// The form `section`'s box gives; `None`, listed as its issue, for one naming no box or one of no size.
  fn read_shape(section: &mut ConfigReader<'_, '_>) -> Option<CreatureShape> {
    let center: Vec3 = section.require(Self::CENTER_KEY)?;
    let size: Vec3 = section.require(Self::SIZE_KEY)?;
    let radius: f32 = size.x.min(size.z);
    let man: f32 = CharacterControllerSettings::default().mass;
    let mut mass: f32 = section.read_or(Self::MASS_KEY, man);

    if mass <= 0.0 {
      section.push_key(Self::MASS_KEY, "is no mass above 0, so a man's stands for it");
      mass = man;
    }

    match ObstacleShape::new(&[Self::of_box(center, size)]) {
      Ok(obstacle) => Some(CreatureShape {
        obstacle,
        height: (2.0 * size.y).max(2.0 * radius + Self::LEAST_CYLINDER),
        radius,
        mass,
        knockdown_speed: section.read_or(Self::KNOCKDOWN_KEY, CreatureShape::KNOCKDOWN_SPEED),
        fatal_factor: section.read_or(Self::FATAL_KEY, CreatureShape::FATAL_FACTOR),
      }),
      Err(error) => {
        section.push_issue(format!("its box stands as no form: {error}"));

        None
      }
    }
  }
}
