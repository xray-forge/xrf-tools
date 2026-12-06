use xrf_game_objects::StateDigest;

use crate::archive::state_archive::StateArchive;
use crate::archive::state_field::StateField;
use crate::archive::transient_kind::TransientKind;

/// Lists every part the walk names in its order, the coverage of saves and digests that tests and reads compare.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FieldListArchive {
  pub fields: Vec<StateField>,
}

impl StateArchive for FieldListArchive {
  fn save(&mut self, name: &'static str, _state: &dyn StateDigest) {
    self.fields.push(StateField { name, transient: None });
  }

  fn skip(&mut self, name: &'static str, kind: TransientKind) {
    self.fields.push(StateField {
      name,
      transient: Some(kind),
    });
  }
}
