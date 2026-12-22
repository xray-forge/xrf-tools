/// What crossing the map costs one creature and where it may go (Detour `dtQueryFilter`, Unreal
/// `FNavigationQueryFilter`): every node a search looks at is asked of this value alone. Every creature walks alike for
/// now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct NavigationFilter;

impl NavigationFilter {
  /// Returns what a step into node `_index` costs the creature where the step alone costs `step`, never less than that;
  /// `None` for a node it may not enter.
  pub(crate) fn find_cost(self, _index: u32, step: u32) -> Option<u32> {
    Some(step)
  }
}
