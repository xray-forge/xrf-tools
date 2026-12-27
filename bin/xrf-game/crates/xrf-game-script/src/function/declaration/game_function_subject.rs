use xrf_game_objects::ObjectId;

use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;

/// What a function is called on: an object by its id, or `()` for one about the world.
pub trait GameFunctionSubject {
  const KIND: GameFunctionSubjectKind;
}

impl GameFunctionSubject for ObjectId {
  const KIND: GameFunctionSubjectKind = GameFunctionSubjectKind::Entity;
}

impl GameFunctionSubject for () {
  const KIND: GameFunctionSubjectKind = GameFunctionSubjectKind::None;
}
