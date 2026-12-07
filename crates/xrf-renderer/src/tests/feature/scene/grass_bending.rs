use xrf_math::glam::{Vec3, Vec4};

use crate::contract::feature::scene::render_grass_bending_settings::RenderGrassBendingSettings;
use crate::feature::scene::grass::draw::grass_wind_uniform::GrassWindUniform;
use crate::host::world::render_grass_bender::RenderGrassBender;

fn shot(at: f32) -> RenderGrassBender {
  RenderGrassBender {
    position: Vec3::new(at, 0.0, 0.0),
    direction: Some(Vec3::Z),
    reach: Some(2.0),
    strength: 0.3,
  }
}

#[test]
fn stands_the_camera_first_then_the_hosts_benders_and_counts_them_for_the_shader() {
  let eye: Vec3 = Vec3::new(1.0, 2.0, 3.0);
  let settings: RenderGrassBendingSettings = RenderGrassBendingSettings::default();
  let bent: GrassWindUniform = GrassWindUniform::default().with_bending((&settings, eye, &[shot(5.0)]), None);

  // The camera bends as the player: the settings' radius over two metres of height, every way, at full strength.
  assert_eq!(bent.benders[0], Vec4::new(1.0, 2.0, 3.0, -1.0));
  assert_eq!(bent.benders[1], Vec4::new(0.0, -99.0, 0.0, 1.0));
  assert_eq!(bent.benders[2], Vec4::new(5.0, 0.0, 0.0, 2.0));
  assert_eq!(bent.benders[3], Vec4::new(0.0, 0.0, 1.0, 0.3));
  // A slot left bends nothing.
  assert_eq!(bent.benders[4], Vec4::ZERO);
  assert_eq!(bent.benders[5], Vec4::new(0.0, -99.0, 0.0, 0.0));
  // Only the slots standing are looped over: the camera's and the one bender's.
  assert_eq!(bent.bending, Vec4::new(1.0, 1.0, 1.0, 2.0));
}

#[test]
fn takes_benders_up_to_the_limit_and_none_while_off() {
  let many: Vec<RenderGrassBender> = (0..20).map(|index| shot(index as f32)).collect();
  let still: RenderGrassBendingSettings = RenderGrassBendingSettings {
    is_camera_bending: false,
    ..RenderGrassBendingSettings::default()
  };
  let bent: GrassWindUniform = GrassWindUniform::default().with_bending((&still, Vec3::ZERO, &many), None);

  assert_eq!(bent.bending.w, (RenderGrassBender::LIMIT + 1) as f32);
  assert_eq!(bent.benders[1].w, 0.0, "the camera no longer bends");
  assert_eq!(bent.benders.last().map(|way| way.w), Some(0.3));

  let off: RenderGrassBendingSettings = RenderGrassBendingSettings {
    is_enabled: false,
    ..RenderGrassBendingSettings::default()
  };
  let unbent: GrassWindUniform = GrassWindUniform::default().with_bending((&off, Vec3::ZERO, &many), None);

  assert_eq!(unbent.bending.w, 0.0);
}

#[test]
fn measures_a_bent_tuft_from_last_frames_benders_or_from_these_on_a_first_frame() {
  let settings: RenderGrassBendingSettings = RenderGrassBendingSettings::default();
  let first: GrassWindUniform = GrassWindUniform::default().with_bending((&settings, Vec3::ZERO, &[]), None);

  assert_eq!(first.previous_benders, first.benders);
  assert_eq!(first.bending.w, 1.0, "the camera alone is looped over");

  let second: GrassWindUniform = GrassWindUniform::default().with_bending((&settings, Vec3::X, &[]), Some(&first));

  assert_eq!(second.previous_benders[0], Vec4::new(0.0, 0.0, 0.0, -1.0));
  assert_eq!(second.benders[0], Vec4::new(1.0, 0.0, 0.0, -1.0));
}

#[test]
fn bends_last_frame_over_last_frames_slots_when_a_bender_leaves() {
  let settings: RenderGrassBendingSettings = RenderGrassBendingSettings::default();
  let with_shot: GrassWindUniform =
    GrassWindUniform::default().with_bending((&settings, Vec3::ZERO, &[shot(5.0)]), None);
  let without: GrassWindUniform =
    GrassWindUniform::default().with_bending((&settings, Vec3::ZERO, &[]), Some(&with_shot));

  // The tufts the shot bent are measured from the bend it left, not from standing straight.
  assert_eq!(without.bending.w, 1.0);
  assert_eq!(without.previous_bending.w, 2.0);
  assert_eq!(without.previous_benders[2], Vec4::new(5.0, 0.0, 0.0, 2.0));
}
