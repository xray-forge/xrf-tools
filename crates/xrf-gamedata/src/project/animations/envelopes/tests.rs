//! Verifies the object motions and post-process effects a project holds under `anims\`, through the animations check.

use std::path::PathBuf;

use xrf_animation_envelope::{AnimationEnvelope, AnimationKey, AnimationShape};
use xrf_anm::{AnmChannel, AnmFile};
use xrf_chunk::ChunkWriter;
use xrf_ppe::PpeFile;
use xrf_testing::GeneratedResources;

use crate::project::animations::animations_verifier::AnimationsVerifier;
use crate::project::gamedata_check::GamedataCheck;
use crate::project::gamedata_check_result::GamedataCheckResult;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_read_options::GamedataProjectReadOptions;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_status::GamedataVerificationStatus;

/// A two-second motion along x, as `COMotion::SaveMotion` frames one.
fn new_motion_bytes(value: f32) -> Vec<u8> {
  new_motion_along_x(vec![linear_key(0.0, 0.0), linear_key(2.0, value)])
}

/// A motion along x keyed at the given keys, in the order given.
fn new_motion_along_x(keys: Vec<AnimationKey>) -> Vec<u8> {
  let line: AnimationEnvelope = AnimationEnvelope {
    keys,
    ..AnimationEnvelope::default()
  };
  let mut channels: [AnimationEnvelope; 6] = Default::default();

  channels[AnmChannel::PositionX.get_index()] = line;

  let motion: AnmFile = AnmFile {
    name: String::new(),
    frame_start: 0,
    frame_end: 60,
    fps: 30.0,
    version: AnmFile::CURRENT_VERSION,
    channels,
  };

  motion.write_to_bytes().unwrap()
}

fn linear_key(time: f32, value: f32) -> AnimationKey {
  AnimationKey {
    value,
    time,
    shape: AnimationShape::Linear,
    ..AnimationKey::default()
  }
}

/// A version 1 effect whose blur is keyed once at `value`.
fn new_effect_bytes(value: f32) -> Vec<u8> {
  let mut effect: PpeFile = PpeFile::default();

  effect.blur.keys.push(AnimationKey {
    value,
    ..AnimationKey::default()
  });

  write_effect(&effect)
}

/// A version 1 effect whose noise granularity falls from 1 to -1 over two seconds, passing zero at one.
fn new_falling_grain_effect_bytes() -> Vec<u8> {
  let mut effect: PpeFile = PpeFile::default();

  effect.noise_granularity.keys = vec![linear_key(0.0, 1.0), linear_key(2.0, -1.0)];

  write_effect(&effect)
}

fn write_effect(effect: &PpeFile) -> Vec<u8> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  effect.write(&mut writer).unwrap();

  writer.buffer
}

fn open_project(name: &str, files: &[(&str, Vec<u8>)]) -> (PathBuf, GamedataProject) {
  let root: PathBuf = GeneratedResources::create_dir(&format!("animations/{name}")).unwrap();

  xrf_fs::create_dir_all(root.join("configs")).unwrap();
  xrf_fs::create_dir_all(root.join("anims")).unwrap();
  xrf_fs::write(root.join("configs").join("system.ltx"), "").unwrap();

  for (path, bytes) in files {
    xrf_fs::write(root.join("anims").join(path), bytes).unwrap();
  }

  let project: GamedataProject = GamedataProject::open(&GamedataProjectReadOptions {
    root: root.clone(),
    ..Default::default()
  })
  .unwrap();

  (root, project)
}

#[test]
fn passes_motions_and_effects_that_read_write_back_and_evaluate() {
  let (root, project) = open_project(
    "valid",
    &[("line.anm", new_motion_bytes(6.0)), ("blur.ppe", new_effect_bytes(0.5))],
  );
  let result = AnimationsVerifier::new(&project, &GamedataProjectVerifyOptions::default())
    .verify()
    .unwrap();

  assert_eq!(result.get_status(), GamedataVerificationStatus::Passed);
  assert!(
    result
      .get_summary()
      .ends_with("1/1 object motions valid, 1/1 post-process effects valid"),
    "{}",
    result.get_summary()
  );

  xrf_fs::remove_dir_all(root).unwrap();
}

#[test]
fn reports_each_way_a_motion_or_effect_is_invalid_under_its_own_rule() {
  let mut extra_chunk: Vec<u8> = new_motion_bytes(6.0);

  // A chunk the engine's `find_chunk` steps over, which the writer therefore does not keep.
  extra_chunk.extend_from_slice(&0x1200_u32.to_le_bytes());
  extra_chunk.extend_from_slice(&2_u32.to_le_bytes());
  extra_chunk.extend_from_slice(&[0xde, 0xad]);

  let truncated: Vec<u8> = new_motion_bytes(6.0)[..20].to_vec();
  let (root, project) = open_project(
    "invalid",
    &[
      ("extra.anm", extra_chunk),
      ("nan.anm", new_motion_bytes(f32::NAN)),
      ("short.anm", truncated),
      (
        "unordered.anm",
        new_motion_along_x(vec![linear_key(0.0, 0.0), linear_key(2.0, 6.0), linear_key(1.0, 3.0)]),
      ),
      ("infinite.ppe", new_effect_bytes(f32::INFINITY)),
      ("grain.ppe", new_falling_grain_effect_bytes()),
    ],
  );
  let result = AnimationsVerifier::new(&project, &GamedataProjectVerifyOptions::default())
    .verify()
    .unwrap();
  let findings: Vec<(String, String)> = result
    .get_findings()
    .iter()
    .map(|finding| {
      (
        finding.subject().unwrap_or_default().to_owned(),
        finding.rule_id().to_string(),
      )
    })
    .collect();

  assert_eq!(result.get_status(), GamedataVerificationStatus::Failed);
  assert!(
    result
      .get_summary()
      .ends_with("0/4 object motions valid, 0/2 post-process effects valid"),
    "{}",
    result.get_summary()
  );
  assert_eq!(
    findings,
    [
      ("anims/extra.anm", "animations.object-motion-round-trip"),
      ("anims/nan.anm", "animations.object-motion-value"),
      ("anims/short.anm", "animations.object-motion-read"),
      ("anims/unordered.anm", "animations.object-motion-key-order"),
      ("anims/grain.ppe", "animations.post-process-noise-granularity"),
      ("anims/infinite.ppe", "animations.post-process-value"),
    ]
    .map(|(path, rule)| (path.to_owned(), rule.to_owned()))
  );
  assert_eq!(
    result.get_findings()[1].message(),
    "Channel 'position x' evaluates to NaN at time 1.000"
  );
  assert_eq!(
    result.get_findings()[3].message(),
    "Channel 'position x' has a key at time 1.000 after one at time 2.000"
  );
  assert_eq!(
    result.get_findings()[4].message(),
    "Noise granularity reaches 0.000 at time 1.000, which the engine refuses at full strength"
  );

  xrf_fs::remove_dir_all(root).unwrap();
}
