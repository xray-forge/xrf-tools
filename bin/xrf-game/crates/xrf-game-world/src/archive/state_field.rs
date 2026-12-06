use crate::archive::transient_kind::TransientKind;

/// One part of the state as a walk names it: saved, or transient for a reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateField {
  pub name: &'static str,
  /// `None` for a saved part.
  pub transient: Option<TransientKind>,
}
