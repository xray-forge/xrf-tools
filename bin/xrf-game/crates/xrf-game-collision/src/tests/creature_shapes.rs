//! Stands each creature section in X-Ray's AI character form, a capsule its first box sizes.

use xrf_game_config::ConfigFile;
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{CharacterControllerSettings, ObstaclePart};

use crate::creature::creature_shapes::CreatureShapes;

#[test]
fn stands_each_section_naming_a_first_box_in_a_form_and_leaves_one_without_a_box() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[stm_stalker]\nph_box0_center = 0.0, 0.9, 0.0\nph_box0_size = 0.35, 0.9, 0.35\n\
     [m_dog]\nph_box0_center = 0.0, 0.5, 0.0\nph_box0_size = 0.6, 0.5, 0.3\nph_mass = 40\n\
     [m_ghost]\nph_box0_center = 0.0, 0.5, 0.0\nph_box0_size = 0.3, 0.5, 0.3\nph_mass = 0\n\
     [wpn_ak74]\ncost = 100\n",
  )
  .expect("the configs");
  let shapes: CreatureShapes = CreatureShapes::read(&system);

  assert!(shapes.find("stm_stalker").is_some());
  assert_eq!(shapes.find("m_dog").map(|shape| shape.mass), Some(40.0));
  assert_eq!(
    shapes.find("m_ghost").map(|shape| shape.mass),
    Some(CharacterControllerSettings::default().mass),
    "no body weighs nothing"
  );
  assert!(shapes.find("wpn_ak74").is_none());
}

/// Asserts `part` is an upright capsule about `center` of `half_height` and `radius`.
fn assert_capsule(part: ObstaclePart, center: Vec3, half_height: f32, radius: f32) {
  let ObstaclePart::Capsule {
    center: actual_center,
    rotation,
    half_height: actual_half_height,
    radius: actual_radius,
  } = part
  else {
    panic!("expect a capsule, not {part:?}");
  };

  assert!(
    actual_center.abs_diff_eq(center, 1e-6) && rotation == Quat::IDENTITY,
    "{part:?}"
  );
  assert!(
    (actual_half_height - half_height).abs() < 1e-6 && (actual_radius - radius).abs() < 1e-6,
    "{part:?}"
  );
}

#[test]
fn sizes_the_capsule_as_the_ai_character_is_its_radius_the_narrower_half_width_and_its_height_the_boxs() {
  // A stalker: 0.7 m across and 1.8 m tall from its feet.
  assert_capsule(
    CreatureShapes::of_box(Vec3::new(0.0, 0.9, 0.0), Vec3::new(0.35, 0.9, 0.35)),
    Vec3::new(0.0, 0.9, 0.0),
    0.55,
    0.35,
  );
  assert_capsule(
    CreatureShapes::of_box(Vec3::new(0.0, 0.5, 0.0), Vec3::new(0.6, 0.5, 0.3)),
    Vec3::new(0.0, 0.5, 0.0),
    0.2,
    0.3,
  );
}
