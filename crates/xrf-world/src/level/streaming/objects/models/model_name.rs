use std::sync::Arc;

/// What a model is read and posted as: the visual, and the cycle whose first frame poses it, none for the visual's own
/// `idle`. One visual posed by two cycles is two models.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct ModelName {
  pub visual: Arc<str>,
  pub pose: Option<Arc<str>>,
}
