//! How far a tree's sounds carry to creatures, read from the start of each sound's file.

use std::path::PathBuf;

use xrf_game_sound::SoundRangeSource;
use xrf_gamemtl::GameMtlFile;
use xrf_sound::fixtures::VorbisNoiseFixture;
use xrf_sound::{SoundFile, XraySoundParameters};
use xrf_testing::GeneratedTree;

use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;

#[test]
fn reads_how_far_a_sound_carries_from_its_files_start_and_refuses_one_missing_or_broken() {
  let sound: Vec<u8> = SoundFile::write_parameters(
    &VorbisNoiseFixture::sound(1, 400),
    &XraySoundParameters {
      max_ai_distance: 90.0,
      ..XraySoundParameters::default()
    },
  )
  .expect("the sound is written");

  assert!(
    sound.len() > SoundFile::PARAMETERS_HEAD_SIZE,
    "longer than what is read"
  );

  let root: PathBuf = GeneratedTree::fill(
    "game/host-sounds",
    &[
      ("configs/system.ltx", Vec::new()),
      ("sounds/weapons/shot.ogg", sound),
      ("sounds/weapons/broken.ogg", b"no sound".to_vec()),
    ],
  )
  .expect("the tree is written");
  let tree: GameFileSystem = GameFileSystem::mount(&root).expect("the tree mounts");
  let configs: GameConfigs = tree.open_configs().expect("the configs open");
  let host: GameHost = GameHost::new(tree, configs, GameMtlFile::new(Vec::new(), Vec::new()));

  assert_eq!(host.read_range("weapons\\shot").expect("the sound reads"), 90.0);
  assert!(host.read_range("weapons\\broken").is_err());
  assert!(host.read_range("weapons\\missing").is_err());
}
