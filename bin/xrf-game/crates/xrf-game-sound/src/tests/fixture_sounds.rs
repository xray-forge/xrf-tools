use std::sync::Arc;

use xrf_game_world::{Persistent, Store};

use crate::{LastStepSound, MaterialSoundTable, MaterialSoundsConfig};

pub(crate) struct FixtureSounds {
  pub table: Arc<MaterialSoundTable>,
  pub config: MaterialSoundsConfig,
  pub last_steps: Store<LastStepSound, Persistent>,
}
