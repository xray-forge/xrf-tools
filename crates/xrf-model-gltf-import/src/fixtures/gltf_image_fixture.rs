use xrf_gltf::json::image::MimeType;
use xrf_gltf::json::{Accessor, Image, Index, Texture};
use xrf_gltf::{GltfBuilder, json};

/// Picture that a part of a model is coloured by.
pub enum GltfImageFixture {
  /// Bytes in the file itself.
  Inside(Vec<u8>),
  /// File that the model names by its path from there.
  Named(&'static str),
}

impl GltfImageFixture {
  /// Adds the picture to a document and returns the texture that shows it.
  pub(crate) fn push_into(self, builder: &mut GltfBuilder) -> Index<Texture> {
    let (buffer_view, uri) = match self {
      Self::Inside(mut bytes) => {
        // A picture ends itself, so a byte after it does no harm.
        bytes.resize(bytes.len().next_multiple_of(2), 0);

        let words: Vec<u16> = bytes.as_chunks().0.iter().copied().map(u16::from_le_bytes).collect();
        let array: Index<Accessor> = builder.push_indices(&words);

        (builder.get_document().accessors[array.value()].buffer_view, None)
      }
      Self::Named(path) => (None, Some(String::from(path))),
    };
    let source: Index<Image> = builder.push(Image {
      mime_type: buffer_view.map(|_| MimeType(String::from("image/png"))),
      buffer_view,
      name: None,
      uri,
      extensions: None,
      extras: json::Extras::default(),
    });

    builder.push(Texture {
      name: None,
      sampler: None,
      source,
      extensions: None,
      extras: json::Extras::default(),
    })
  }
}
