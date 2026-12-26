use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_session::{SessionPart, SessionParts, SessionSnapshot};
use xrf_vfs::{XrayInputRecord, XraySearch};

use crate::level::SelectedLevel;
use crate::parts::LevelCollisionForm;

/// Change event name of the collision form part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_COLLISION_FORM_PART: &str = "collisionForm";

/// Collision form of a level, read once for the data derived from it.
///
/// The part is transient: the parsed form of a large level takes tens of megabytes, which nothing needs once the
/// derived parts are built.
pub struct LevelCollisionFormPart;

impl SessionPart for LevelCollisionFormPart {
  type Value = XrfResult<Arc<LevelCollisionForm>>;

  const NAME: &'static str = LEVEL_COLLISION_FORM_PART;

  const IS_TRANSIENT: bool = true;
}

impl LevelCollisionFormPart {
  /// Returns `parts` with `form` kept as the collision form part, read from `inputs` at open.
  pub(crate) fn with(
    parts: SessionParts,
    form: XrfResult<Arc<LevelCollisionForm>>,
    inputs: XrayInputRecord,
  ) -> SessionParts {
    parts.with::<Self>(form, inputs)
  }

  /// Returns the open level's collision form, read on first request and kept only while a reader depending on it runs.
  ///
  /// # Errors
  ///
  /// Returns the collision form read error, repeated on later requests while it is kept.
  pub fn get(current: &SessionSnapshot<SelectedLevel>, search: &XraySearch) -> XrfResult<Arc<LevelCollisionForm>> {
    current.parts.get_or_record::<Self>(search, |search| {
      LevelCollisionForm::read(&current.source, search).map(Arc::new)
    })
  }
}
