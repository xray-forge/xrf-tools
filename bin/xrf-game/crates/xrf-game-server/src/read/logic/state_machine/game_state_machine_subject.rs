use serde::Serialize;

/// Entity that a state machine runs for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateMachineSubject {
  pub id: u64,
  pub name: String,
}

impl GameStateMachineSubject {
  /// Describes it as `find` lists it: `7327 zat_door`.
  pub fn describe(&self) -> String {
    format!("{} {}", self.id, self.name)
  }
}
