use xrf_game_objects::ObjectId;

/// What a medicine does at once to a creature's health, as `CEntityCondition::ApplyInfluence` hands it on: the health
/// it gives (`ChangeHealth`) and the size it closes each kind of each wound by (`ChangeBleeding`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatureMedicine {
  pub creature: ObjectId,
  pub health: f32,
  pub wounds: f32,
}
