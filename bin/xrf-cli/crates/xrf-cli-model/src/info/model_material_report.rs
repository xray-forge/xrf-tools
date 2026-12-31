use serde::Serialize;
use xrf_error::XrfResult;
use xrf_gltf::{GltfFile, GltfImageSource, Material};
use xrf_hash::{ContentKey, DigestHex};

/// Material of a glTF model, and the picture of its base colour.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelMaterialReport {
  pub(crate) name: String,
  /// Path of the picture from the model's directory, or its address.
  picture_path: Option<String>,
  /// Bytes that a picture takes in the model itself.
  picture_bytes: Option<usize>,
  /// Start of the content key of a picture in the model, which tells one from another of its size.
  picture_key: Option<String>,
}

impl ModelMaterialReport {
  /// Reads what `material` is coloured by.
  ///
  /// # Errors
  ///
  /// Returns an error when its picture passes the end of the file.
  pub(crate) fn read(file: &GltfFile, material: &Material<'_>) -> XrfResult<Self> {
    let picture: Option<GltfImageSource<'_>> = match material.pbr_metallic_roughness().base_color_texture() {
      Some(it) => file.find_image(it.texture().source().index())?,
      None => None,
    };
    let (picture_path, held): (Option<String>, Option<&[u8]>) = match picture {
      Some(GltfImageSource::File(path)) => (Some(path), None),
      Some(GltfImageSource::Buffer(bytes)) => (None, Some(bytes)),
      Some(GltfImageSource::Text(text)) if text.starts_with("data:") => (None, Some(text.as_bytes())),
      Some(GltfImageSource::Text(address)) => (Some(String::from(address)), None),
      None => (None, None),
    };

    Ok(Self {
      name: String::from(material.name().unwrap_or("a material without a name")),
      picture_path,
      picture_bytes: held.map(<[u8]>::len),
      picture_key: held.map(|it| DigestHex(&ContentKey::of(it)[..4]).to_string()),
    })
  }

  /// Formats the material as a line.
  pub(crate) fn format_line(&self) -> String {
    let picture: String = match (&self.picture_path, self.picture_bytes, &self.picture_key) {
      (Some(path), _, _) => path.clone(),
      (None, Some(bytes), Some(key)) => format!("picture {key} of {bytes} bytes in the model"),
      _ => String::from("no picture"),
    };

    format!("  {}: {picture}", self.name)
  }
}
