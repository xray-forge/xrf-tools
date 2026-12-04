use std::sync::Arc;

/// Model identity: visual, and posing cycle (`None` for `idle`) or whether its host animates it, its skin kept. One
/// visual in two poses is two models.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct ModelName {
  pub visual: Arc<str>,
  pub pose: Option<Arc<str>>,
  pub is_animated: bool,
}
