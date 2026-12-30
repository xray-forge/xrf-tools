use crate::rule::sound_directory::SoundDirectory;
use crate::rule::sound_mask::SoundMask;

/// Sounds that a rule is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SoundRuleScope {
  /// Sounds in the directory and in those below it.
  Directory(SoundDirectory),
  /// Sounds that any of these masks fits.
  Files(Vec<SoundMask>),
}
