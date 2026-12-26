/// Textures the game loads one step coarser, from `reduce_lod_texture_list` in `system.ltx`.
///
/// A reference is reduced when it contains any listed part, ignoring case.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct XrayReducedTextures {
  parts: Vec<String>,
}

impl XrayReducedTextures {
  /// Section of `system.ltx` that lists them, one part per key.
  pub const SECTION: &'static str = "reduce_lod_texture_list";

  /// Creates the list from the section's keys.
  pub fn new<T: AsRef<str>>(parts: impl IntoIterator<Item = T>) -> Self {
    Self {
      parts: parts.into_iter().map(|part| part.as_ref().to_lowercase()).collect(),
    }
  }

  /// Returns whether a texture is loaded one step coarser.
  pub fn is_reduced(&self, reference: &str) -> bool {
    let reference: String = reference.to_lowercase();

    self.parts.iter().any(|part| reference.contains(part.as_str()))
  }
}
