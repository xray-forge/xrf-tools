use std::collections::BTreeMap;
use std::sync::Arc;

use xrf_anm::AnmFile;
use xrf_error::XrfResult;
use xrf_vfs::XraySearch;

use crate::host::game_file_system::GameFileSystem;
use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;
use crate::view::camera_effects::game_move_effect::GameMoveEffect;

/// What the actor view's camera effects play, read as a game starts: the head bob's settings and the move animations
/// the tree holds.
#[derive(Clone, Debug, Default)]
pub(crate) struct GameCameraEffectsConfig {
  pub head_bob: GameHeadBobConfig,
  /// Move animations by the move starting them; a move the tree has none for plays none, as X-Ray checks
  /// `FS.exist` first.
  pub moves: BTreeMap<GameMoveEffect, Arc<AnmFile>>,
}

impl GameCameraEffectsConfig {
  /// Reads the move animations of `tree` beside `head_bob`. A missing animation is left out; one that does not read is
  /// left out with a warning.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub(crate) fn read(tree: &GameFileSystem, head_bob: GameHeadBobConfig) -> XrfResult<Self> {
    let search: XraySearch = tree.search()?;
    let mut moves: BTreeMap<GameMoveEffect, Arc<AnmFile>> = BTreeMap::new();

    for effect in GameMoveEffect::ALL {
      let path: String = format!("{}\\{}", GameMoveEffect::DIRECTORY, effect.get_file_name());

      if search.find(&path)?.is_none() {
        continue;
      }

      match search.read(&path).and_then(AnmFile::read_from_bytes) {
        Ok(animation) => {
          moves.insert(effect, Arc::new(animation));
        }
        Err(error) => log::warn!("The move camera effect {path} does not read and plays no more: {error}"),
      }
    }

    log::info!(
      "Move camera effects: {} of {} in the tree",
      moves.len(),
      GameMoveEffect::ALL.len()
    );

    Ok(Self { head_bob, moves })
  }
}
