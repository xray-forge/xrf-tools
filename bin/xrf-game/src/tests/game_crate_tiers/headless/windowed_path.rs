use std::fmt::{self, Display, Formatter};

use crate::tests::game_crate_tiers::tiers::tier::Tier;

/// The shortest path of normal dependencies from a crate of a headless tier to a windowed crate, the start first.
pub(super) struct WindowedPath<'a> {
  pub(super) tier: &'static Tier,
  pub(super) path: Vec<&'a str>,
}

impl Display for WindowedPath<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(
      formatter,
      "{} ({}) -> {}\n  The simulation builds with no window: move the piece that needs it into presentation, or split \
       its data into a crate that names no window.",
      self.path[0],
      self.tier.name,
      self.path[1..].join(" -> ")
    )
  }
}
