/// Value that a later line of the same key replaced on reading, under [`crate::IniRepeatedKey::LastValueKept`]; a write
/// leaves it out, as the engine does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IniOverride {
  pub section: String,
  pub key: String,
  /// Dropped value.
  pub value: String,
  /// One-based line of the later field that replaced it.
  pub line: usize,
}
