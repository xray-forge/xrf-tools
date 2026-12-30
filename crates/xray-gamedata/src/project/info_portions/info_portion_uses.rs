use crate::project::info_portions::info_portion_place::InfoPortionPlace;

/// Uses of one info portion in a tree: the first place of each role, and flags for its other uses.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct InfoPortionUses {
  /// First `info_*.xml` declaring it.
  pub(crate) declared: Option<InfoPortionPlace>,
  /// First condlist effect, dialog `give_info`, known info section, spawned document or script call giving it.
  pub(crate) given: Option<InfoPortionPlace>,
  /// First `give_info` in a dialog file that `system.ltx` does not list, so the engine never loads it.
  pub(crate) given_unlisted: Option<InfoPortionPlace>,
  /// First debug scene starting with it.
  pub(crate) given_by_debug_scene: Option<InfoPortionPlace>,
  /// First condlist effect, dialog `disable_info` or `<disable>` of another portion taking it away.
  pub(crate) taken: Option<InfoPortionPlace>,
  /// First condlist condition, dialog `has_info` or dialog `dont_has_info` that the engine reads it in.
  pub(crate) read: Option<InfoPortionPlace>,
  /// Whether a script reads it through a known call, such as `has_alife_info`.
  pub(crate) is_script_read: bool,
  /// Whether a script names it with an unknown use: in an unknown call, in a table, or through a family prefix.
  pub(crate) is_scripted: bool,
  /// Whether it is passed to a condlist function, which may give or read it.
  pub(crate) is_passed: bool,
  /// Whether its declaration opens dialogs or takes other portions away.
  pub(crate) is_effective: bool,
  /// Whether the engine gives it itself, as a window opens or closes.
  pub(crate) is_given_by_engine: bool,
}

impl InfoPortionUses {
  /// Returns the first place reading the portion when nothing gives it or may give it: no file, script, condlist
  /// function or debug scene, nor the engine.
  pub(crate) fn find_read_only(&self) -> Option<&InfoPortionPlace> {
    self.read.as_ref().filter(|_| !self.is_given_anyhow())
  }

  /// Returns whether anything may give the portion: a giver in the tree, a debug scene, the engine, or a script or
  /// condlist function with an unknown use.
  fn is_given_anyhow(&self) -> bool {
    self.given.is_some()
      || self.given_by_debug_scene.is_some()
      || self.is_given_by_engine
      || self.is_scripted
      || self.is_passed
  }

  /// Returns the first place giving the portion when nothing reads it or may read it, and its declaration does nothing.
  pub(crate) fn find_unread(&self) -> Option<&InfoPortionPlace> {
    self.given.as_ref().filter(|_| {
      self.read.is_none() && !self.is_script_read && !self.is_scripted && !self.is_passed && !self.is_effective
    })
  }

  /// Returns the declaration of a portion that opens a dialog or takes other portions away, when nothing may give it.
  pub(crate) fn find_unreachable(&self) -> Option<&InfoPortionPlace> {
    self
      .declared
      .as_ref()
      .filter(|_| self.is_effective && !self.is_given_anyhow())
  }
}
