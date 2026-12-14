use std::sync::Arc;

use xrf_game_world::{Persistent, Store};

use crate::{LastStepSound, MaterialSoundTable, MaterialSoundsConfig};

/// The sounds' table and volumes with the rows of the last step sounds, as the game keeps them in its static data and
/// world.
pub(crate) struct FixtureSounds {
  pub table: Arc<MaterialSoundTable>,
  pub config: MaterialSoundsConfig,
  pub last_steps: Store<LastStepSound, Persistent>,
}
