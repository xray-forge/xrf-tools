/// Closeness of a rule's fit to a sound. Rules that fit one equally closely are in a tie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SoundRuleCloseness {
  /// By its exact path.
  File,
  /// By a mask with this many characters besides `*`.
  Mask(usize),
  /// By a directory whose path is this long.
  Directory(usize),
}
