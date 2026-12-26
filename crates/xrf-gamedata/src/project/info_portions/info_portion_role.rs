/// Role of an info portion in one mention.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum InfoPortionRole {
  /// Declared in an `info_*.xml`.
  Declared,
  /// Given to the actor by a condlist effect `%+name%`, a dialog's `give_info` or a spawned document.
  Given,
  /// Given by a dialog file that `system.ltx` does not list, so the engine never loads it.
  GivenUnlisted,
  /// Given by a developer menu to start a debug scene of `scripts\scenes.ltx`.
  GivenByDebugScene,
  /// Taken away by a condlist effect `%-name%` or a dialog's `disable_info`.
  Taken,
  /// Read by a condlist condition `{+name}` or `{-name}`, or a dialog's `has_info` or `dont_has_info`.
  Read,
  /// Passed to a condlist function that may give it, such as `=zat_b29_create_random_infop(name:...)`.
  Passed,
}
