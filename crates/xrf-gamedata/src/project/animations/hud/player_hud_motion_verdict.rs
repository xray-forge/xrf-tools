use xrf_collections::BTreeSet;

/// Result of checking the requested motions: a message per motion some hands cannot play, and those hands.
#[derive(Debug, Default)]
pub(crate) struct PlayerHudMotionVerdict {
  pub(crate) messages: Vec<String>,
  pub(crate) invalid_hands: BTreeSet<String>,
}
