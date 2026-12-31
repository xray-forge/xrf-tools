/// Name of a sound, which decides where its settings come from.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SoundReference {
  /// Name of a sound definition, which has the recordings and their settings.
  Definition(String),
  /// Path of a recording relative to `sounds\`, without extension, whose settings the tree has by path.
  Path(String),
}
