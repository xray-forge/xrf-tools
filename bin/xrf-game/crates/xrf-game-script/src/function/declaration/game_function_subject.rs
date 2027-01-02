use xrf_game_objects::ObjectId;

use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;

/// Subject that a function is called on: an object by its id, `()` for one about the world, or an `Option` for one
/// about either.
pub trait GameFunctionSubject: Sized {
  const KIND: GameFunctionSubjectKind;

  /// Returns the subject of a call on `object`, or `None` when the function needs one and gets none.
  fn from_object(object: Option<ObjectId>) -> Option<Self>;
}

impl GameFunctionSubject for ObjectId {
  const KIND: GameFunctionSubjectKind = GameFunctionSubjectKind::Object;

  fn from_object(object: Option<ObjectId>) -> Option<Self> {
    object
  }
}

impl GameFunctionSubject for Option<ObjectId> {
  const KIND: GameFunctionSubjectKind = GameFunctionSubjectKind::OptionalObject;

  fn from_object(object: Option<ObjectId>) -> Option<Self> {
    Some(object)
  }
}

impl GameFunctionSubject for () {
  const KIND: GameFunctionSubjectKind = GameFunctionSubjectKind::None;

  fn from_object(_: Option<ObjectId>) -> Option<Self> {
    Some(())
  }
}
