use std::path::Path;

/// Form a glTF file is written in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GltfFormat {
  /// One `.glb` file with the document and its arrays.
  #[default]
  Binary,
  /// A `.gltf` text with the document, and a `.bin` file beside it with the arrays.
  Text,
}

impl GltfFormat {
  pub const ALL: [Self; 2] = [Self::Binary, Self::Text];
  /// Extension of the file of arrays beside a [`Self::Text`].
  pub const BUFFER_EXTENSION: &'static str = "bin";

  /// Returns the extension of the file with the document, without a dot.
  pub const fn get_extension(self) -> &'static str {
    match self {
      Self::Binary => "glb",
      Self::Text => "gltf",
    }
  }

  /// Returns the other form.
  pub const fn get_other(self) -> Self {
    match self {
      Self::Binary => Self::Text,
      Self::Text => Self::Binary,
    }
  }

  /// Finds the form that a file has by its extension, in any case.
  pub fn find_by_path(path: &Path) -> Option<Self> {
    let extension: &str = path.extension()?.to_str()?;

    Self::ALL
      .into_iter()
      .find(|it| it.get_extension().eq_ignore_ascii_case(extension))
  }
}
