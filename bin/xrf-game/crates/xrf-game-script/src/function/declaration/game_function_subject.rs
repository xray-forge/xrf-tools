use xrf_game_objects::ObjectId;

use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;

/// Subject that a function is called on: an object by its id, `()` for one about the world, or an `Option` for one
/// about either.
pub trait GameFunctionSubject: Sized {
  const KIND: GameFunctionSubjectKind;

  /// Returns the subject of a call on `entity`, or `None` when the function needs one and gets none.
  fn from_entity(entity: Option<ObjectId>) -> Option<Self>;
}

impl GameFunctionSubject for ObjectId {
  const KIND: GameFunctionSubjectKind = GameFunctionSubjectKind::Entity;

  fn from_entity(entity: Option<ObjectId>) -> Option<Self> {
    entity
  }
}

impl GameFunctionSubject for Option<ObjectId> {
  const KIND: GameFunctionSubjectKind = GameFunctionSubjectKind::OptionalEntity;

  fn from_entity(entity: Option<ObjectId>) -> Option<Self> {
    Some(entity)
  }
}

impl GameFunctionSubject for () {
  const KIND: GameFunctionSubjectKind = GameFunctionSubjectKind::None;

  fn from_entity(_: Option<ObjectId>) -> Option<Self> {
    Some(())
  }
}
