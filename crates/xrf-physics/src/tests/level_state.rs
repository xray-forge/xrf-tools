#![expect(
  unsafe_code,
  reason = "restores states the tests saved, and what came of them by accident"
)]

use xrf_error::XrfResult;
use xrf_gamemtl::GameMtlFile;
use xrf_level::LevelCformGeometry;

use crate::level::physics_level::PhysicsLevel;
use crate::tests::form::Form;
use crate::tests::level_build::{create_strip, save_shapes};

/// Restores `bytes` under `fingerprint`.
fn restore(bytes: &[u8], fingerprint: &[u8; 16]) -> XrfResult<PhysicsLevel> {
  // SAFETY: every state restored here is one the test saved, or a truncation or damage of it, which the checks refuse.
  unsafe { PhysicsLevel::restore_state(bytes, fingerprint) }
}

/// The key the strip's form is taken to have.
const STRIP: [u8; 16] = [1; 16];

/// The strip's level, its fingerprint over `form` as its form's key, and its saved state.
fn save_strip(form: &[u8; 16]) -> (PhysicsLevel, [u8; 16], Vec<u8>) {
  let geometry: LevelCformGeometry = create_strip();
  let materials: GameMtlFile = Form::create_materials();
  let level: PhysicsLevel = PhysicsLevel::of_cform(&geometry, &materials).expect("a level");
  let fingerprint: [u8; 16] = PhysicsLevel::fingerprint(form, &materials);
  let state: Vec<u8> = level.save_state(&fingerprint).expect("a saved state");

  (level, fingerprint, state)
}

#[test]
fn restores_the_level_it_saved() {
  let (level, fingerprint, state) = save_strip(&STRIP);
  let restored: PhysicsLevel = restore(&state, &fingerprint).expect("restored");

  assert_eq!(save_shapes(&restored), save_shapes(&level), "the same shapes");
  assert_eq!(
    (restored.get_passable(), restored.get_dropped(), restored.bounds),
    (level.get_passable(), level.get_dropped(), level.bounds)
  );
  assert_eq!(restored.save_state(&fingerprint).expect("saved again"), state);
}

#[test]
fn refuses_a_state_of_another_form_or_other_materials() {
  let (_, _, state) = save_strip(&STRIP);

  for other in [
    PhysicsLevel::fingerprint(&[2; 16], &Form::create_materials()),
    PhysicsLevel::fingerprint(&STRIP, &GameMtlFile::new(Vec::new(), Vec::new())),
  ] {
    let Err(error) = restore(&state, &other) else {
      panic!("a state of another fingerprint restored");
    };

    assert!(error.to_string().contains("another form or other materials"), "{error}");
  }
}

#[test]
fn refuses_a_truncated_or_damaged_state() {
  let (_, fingerprint, state) = save_strip(&STRIP);
  // The last byte is the injurious shape's, past every header, so only the engine's checksum can tell.
  let mut damaged: Vec<u8> = state.clone();
  let last: usize = damaged.len() - 1;

  damaged[last] ^= 0x40;

  for (bytes, reason) in [
    (&state[..state.len() - 1], "is truncated"),
    (&state[..40], "is truncated"),
    (&damaged[..], "checksum does not match"),
    (&[state.as_slice(), &[0]].concat()[..], "has bytes past its end"),
  ] {
    let Err(error) = restore(bytes, &fingerprint) else {
      panic!("a state that {reason} restored");
    };

    assert!(error.to_string().contains(reason), "{error}");
  }
}
