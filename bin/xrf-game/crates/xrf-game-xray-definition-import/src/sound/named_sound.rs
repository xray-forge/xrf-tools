use xrf_sound_xray_import::ImportedSound;

/// Sound that rules can be made for.
#[derive(Clone, Debug)]
pub(crate) struct NamedSound {
  /// Name of the sound in rules.
  pub(crate) name: String,
  pub(crate) imported: ImportedSound,
}
