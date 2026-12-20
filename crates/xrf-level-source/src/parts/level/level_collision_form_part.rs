use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_session::{SessionPart, SessionParts, SessionSnapshot};
use xrf_vfs::{XrayInputRecord, XraySearch};

use crate::level::SelectedLevel;
use crate::parts::LevelCollisionForm;

/// Change event name of the collision form part.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const LEVEL_COLLISION_FORM_PART: &str = "collisionForm";

/// A level's collision form, read once for what is derived from it: the collision tracer, the grass and the start, and
/// a host's physics. Transient, as the parsed form of a large level holds tens of megabytes no reader needs once its
/// own part is built.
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

  /// Returns the open level's collision form, read on first request and kept while a reader naming it runs.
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
