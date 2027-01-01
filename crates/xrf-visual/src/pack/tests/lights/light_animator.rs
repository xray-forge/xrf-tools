use std::time::Duration;

use xray_light_anim::{LightAnimItem, LightAnimKey};
use xrf_math::glam::Vec3;

use crate::data::lights::light_animator_description::LightAnimatorDescription;
use crate::data::lights::light_animator_key::LightAnimatorKey;

fn at(seconds: f64) -> Duration {
  Duration::from_secs_f64(seconds)
}

fn animator() -> LightAnimatorDescription {
  LightAnimatorDescription {
    fps: 10.0,
    frame_count: 20,
    keys: vec![
      LightAnimatorKey {
        frame: 0,
        color: [0.0, 0.0, 0.0],
      },
      LightAnimatorKey {
        frame: 10,
        color: [200.0, 100.0, 50.0],
      },
      LightAnimatorKey {
        frame: 15,
        color: [100.0, 100.0, 100.0],
      },
    ],
  }
}

#[test]
fn holds_a_keys_colour_and_blends_between_keys() {
  assert_eq!(animator().get_color(10.0), Vec3::new(200.0, 100.0, 50.0));
  assert_eq!(animator().get_color(5.0), Vec3::new(100.0, 50.0, 25.0));
  assert_eq!(animator().get_color(12.0), Vec3::new(160.0, 100.0, 70.0));
  assert_eq!(animator().get_color(19.0), Vec3::new(100.0, 100.0, 100.0));
}

#[test]
fn steps_time_to_frames_and_loops() {
  assert_eq!(animator().get_color_at(at(0.55)), Vec3::new(100.0, 50.0, 25.0));
  assert_eq!(animator().get_color_at(at(2.55)), Vec3::new(100.0, 50.0, 25.0));
  assert_eq!(animator().get_color_at(at(1.0)), Vec3::new(200.0, 100.0, 50.0));
}

/// `color_argb_f` floors each channel to a byte, so the engine's colour is up to one step lower.
fn assert_matches_the_engine(played: Vec3, engine: u32, at: &str) {
  let engine: Vec3 = Vec3::new(
    ((engine >> 16) & 0xFF) as f32,
    ((engine >> 8) & 0xFF) as f32,
    (engine & 0xFF) as f32,
  );

  assert!(
    (played - engine).abs().max_element() <= 1.0,
    "{at}: played {played}, by the engine {engine}"
  );
}

#[test]
fn plays_what_the_engines_light_animation_computes() {
  // The keys of `svet_01`, which has a key before frame 0 in every shipped library, and an uneven flicker.
  let items: [LightAnimItem; 2] = [
    LightAnimItem {
      name: String::from("svet_01"),
      fps: 30.0,
      frame_count: 30,
      keys: [
        (-1, 0x00E9_CE72),
        (0, 0x00FF_C066),
        (15, 0x00FC_CA84),
        (29, 0x00FF_C066),
      ]
      .map(|(frame, color)| LightAnimKey { frame, color })
      .to_vec(),
    },
    LightAnimItem {
      name: String::from("flicker"),
      fps: 15.0,
      frame_count: 40,
      keys: [
        (0, 0xFF00_0000),
        (3, 0xFF7F_10FF),
        (4, 0xFF01_FE02),
        (17, 0xFF33_6699),
        (40, 0xFFFF_FFFF),
      ]
      .map(|(frame, color)| LightAnimKey { frame, color })
      .to_vec(),
    },
  ];

  for item in &items {
    let animator: LightAnimatorDescription = LightAnimatorDescription::of(item, false);

    for frame in 0..=item.frame_count.cast_signed() {
      assert_matches_the_engine(
        animator.get_color(frame as f32),
        item
          .interpolate_rgb(frame)
          .expect("every frame from zero is keyed at or before"),
        &format!("{} frame {frame}", item.name),
      );
    }

    for step in 0..120 {
      let seconds: f32 = step as f32 * 0.037;
      let color: u32 = item.calculate_rgb(seconds).expect("the animation advances").color;

      assert_matches_the_engine(
        animator.get_color_at(at(f64::from(seconds))),
        color,
        &format!("{} at {seconds} s", item.name),
      );
    }
  }
}
