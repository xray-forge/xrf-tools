use crate::scene::level::page::helpers::view::helper_part_draws::HelperPartDraws;

/// Helper draws of a view: standing objects, moving ones, then singled-out ones on top.
#[derive(Clone, Copy, Default)]
pub(crate) struct HelperDraws<'a> {
  pub every: HelperPartDraws<'a>,
  pub moving: HelperPartDraws<'a>,
  pub singled: HelperPartDraws<'a>,
}

impl<'a> HelperDraws<'a> {
  /// Returns the parts in draw order, singled-out last.
  pub(crate) fn in_order(self) -> [HelperPartDraws<'a>; 3] {
    [self.every, self.moving, self.singled]
  }
}
