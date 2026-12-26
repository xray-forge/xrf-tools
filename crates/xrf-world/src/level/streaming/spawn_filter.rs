use crate::level::streaming::hidden_spawn_groups::HiddenSpawnGroups;

/// Objects left out of a scene this frame, as whole groups and individually.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SpawnFilter<'a> {
  pub groups: HiddenSpawnGroups,
  /// Pick names of the individually hidden objects, ascending.
  pub objects: &'a [u32],
}

impl SpawnFilter<'_> {
  /// Returns whether the object with the pick name `object` in `group` is shown.
  pub(crate) fn is_shown(&self, group: u32, object: u32) -> bool {
    self.groups.is_shown(group) && self.objects.binary_search(&object).is_err()
  }
}
