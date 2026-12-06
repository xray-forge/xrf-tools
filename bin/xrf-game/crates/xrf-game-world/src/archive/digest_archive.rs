use xrf_game_objects::{StateDigest, StateHasher};

use crate::archive::state_archive::StateArchive;
use crate::archive::transient_kind::TransientKind;

/// Digests the saved parts of the state in the walk's order, as the state's digest.
#[derive(Debug)]
pub struct DigestArchive<'a> {
  pub hasher: &'a mut StateHasher,
}

impl StateArchive for DigestArchive<'_> {
  fn save(&mut self, _name: &'static str, state: &dyn StateDigest) {
    state.digest(self.hasher);
  }

  fn skip(&mut self, _name: &'static str, _kind: TransientKind) {}
}
