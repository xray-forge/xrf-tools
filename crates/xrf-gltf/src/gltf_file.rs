use std::borrow::Cow;

use gltf::accessor::DataType;
use gltf::json::validation::Checked;
use gltf::{Accessor, Document, json};
use xrf_error::{XrfError, XrfResult};

use crate::gltf_container::GltfContainer;
use crate::gltf_image::GltfImage;
use crate::gltf_image_source::GltfImageSource;
use crate::gltf_uri::parse_uri;

/// Document of a `.glb` or a `.gltf` whose references are checked, with its arrays.
pub struct GltfFile {
  document: Document,
  buffer: Vec<u8>,
}

impl GltfFile {
  /// Reads a file. `read_beside` returns the content of one that its arrays are in, by its path from the directory of the
  /// glTF file.
  ///
  /// # Errors
  ///
  /// Returns the error of `read_beside`, or an error when the bytes are no glTF, the document breaks the format or needs
  /// an extension, or the arrays are neither in the file nor in one below its directory.
  pub fn read(bytes: &[u8], read_beside: impl Fn(&str) -> XrfResult<Vec<u8>>) -> XrfResult<Self> {
    let container: GltfContainer<'_> = GltfContainer::read(bytes)?;
    let buffer: Vec<u8> = match container.find_buffer_path()? {
      Some(path) => read_beside(&path)?,
      None => container.binary.map(Cow::into_owned).unwrap_or_default(),
    };

    Self::ensure_checkable(&container.root)?;

    let document: Document = Document::from_json(container.root)
      .map_err(|error| XrfError::invalid(format!("The glTF file does not read: {error}")))?;

    Ok(Self { document, buffer })
  }

  /// Returns the document, whose references all lead somewhere.
  pub fn get_document(&self) -> &Document {
    &self.document
  }

  pub(crate) fn into_buffer(self) -> Vec<u8> {
    self.buffer
  }

  /// Refuses what the `gltf` crate takes for granted, in its own check of a document or after it.
  fn ensure_checkable(root: &json::Root) -> XrfResult {
    let has_arrays: bool = root
      .meshes
      .iter()
      .flat_map(|it| &it.primitives)
      .flat_map(|it| it.attributes.values())
      .all(|it| it.value() < root.accessors.len());
    let has_targets: bool = root
      .animations
      .iter()
      .flat_map(|it| &it.channels)
      .all(|it| it.target.node.value() < root.nodes.len() && matches!(it.target.path, Checked::Valid(_)));

    if !has_arrays {
      return Err(XrfError::invalid("A mesh names an array that is not in the glTF file"));
    }

    if !has_targets {
      return Err(XrfError::invalid(
        "A clip moves a node that is not in the glTF file, or in a way the format does not know",
      ));
    }

    Ok(())
  }

  /// Returns the images, each with where its picture is. One that names a file and holds a picture too has the file.
  ///
  /// # Errors
  ///
  /// Returns an error when a picture passes the end of the file's buffer.
  pub fn list_images(&self) -> XrfResult<Vec<GltfImage<'_>>> {
    let document: &json::Root = self.document.as_json();
    let mut images: Vec<GltfImage<'_>> = Vec::with_capacity(document.images.len());

    for (index, image) in document.images.iter().enumerate() {
      let source: GltfImageSource<'_> = match (&image.uri, image.buffer_view.and_then(|it| document.get(it))) {
        (Some(uri), _) => parse_uri(uri).map_or(GltfImageSource::Text(uri), GltfImageSource::File),
        (None, Some(view)) => {
          let start: usize = view.byte_offset.map_or(0, |it| it.0 as usize);

          start
            .checked_add(view.byte_length.0 as usize)
            .and_then(|end| self.buffer.get(start..end))
            .map(GltfImageSource::Buffer)
            .ok_or_else(|| XrfError::invalid(format!("Image {index} passes the end of the file")))?
        }
        // The format wants one of the two.
        (None, None) => continue,
      };
      let mut materials: Vec<&str> = self
        .document
        .materials()
        .filter(|it| {
          it.pbr_metallic_roughness()
            .base_color_texture()
            .is_some_and(|it| it.texture().source().index() == index)
        })
        .filter_map(|it| it.name())
        .collect();

      materials.sort_unstable();
      images.push(GltfImage {
        index,
        source,
        materials,
      });
    }

    Ok(images)
  }

  /// Checks that an array can be read, without reading it.
  ///
  /// # Errors
  ///
  /// Returns an error when the array is sparse, has no data, or passes the end of the file's buffer.
  pub fn check_array(&self, accessor: &Accessor<'_>) -> XrfResult {
    self.list_elements(accessor).map(drop)
  }

  /// Reads the numbers of an array, element after element, with normalized integers as fractions.
  ///
  /// # Errors
  ///
  /// Returns an error when the array is sparse, has no data, or passes the end of the file's buffer.
  pub fn read_numbers(&self, accessor: &Accessor<'_>) -> XrfResult<Vec<f32>> {
    let kind: DataType = accessor.data_type();
    let is_normalized: bool = accessor.normalized();
    // Listed first, so that a length which the file does not hold reserves nothing.
    let elements = self.list_elements(accessor)?;
    let mut numbers: Vec<f32> = Vec::with_capacity(accessor.count() * accessor.dimensions().multiplicity());

    for element in elements {
      numbers.extend(
        element
          .chunks_exact(kind.size())
          .map(|it| Self::read_number(it, kind, is_normalized)),
      );
    }

    Ok(numbers)
  }

  /// Reads the indices of an array, element after element, whatever whole number each is stored as.
  ///
  /// # Errors
  ///
  /// Returns an error when the array holds anything else, is sparse, has no data, or passes the end of the file's
  /// buffer.
  pub fn read_indices(&self, accessor: &Accessor<'_>) -> XrfResult<Vec<u32>> {
    let elements = self.list_elements(accessor)?;

    match accessor.data_type() {
      DataType::U8 => Ok(elements.flatten().copied().map(u32::from).collect()),
      DataType::U16 => Ok(
        elements
          .flat_map(|it| it.as_chunks().0)
          .map(|it| u32::from(u16::from_le_bytes(*it)))
          .collect(),
      ),
      DataType::U32 => Ok(
        elements
          .flat_map(|it| it.as_chunks().0)
          .map(|it| u32::from_le_bytes(*it))
          .collect(),
      ),
      DataType::I8 | DataType::I16 | DataType::F32 => Err(XrfError::invalid(format!(
        "Array {} holds no indices",
        accessor.index()
      ))),
    }
  }

  /// Returns the bytes of each element of an array.
  fn list_elements(&self, accessor: &Accessor<'_>) -> XrfResult<impl Iterator<Item = &[u8]>> {
    let refuse = |reason: &str| XrfError::invalid(format!("Array {} {reason}", accessor.index()));
    let view: gltf::buffer::View<'_> = accessor
      .view()
      .filter(|_| accessor.sparse().is_none())
      .ok_or_else(|| refuse("is sparse or empty, which is not read"))?;
    let view_bytes: &[u8] = view
      .offset()
      .checked_add(view.length())
      .and_then(|end| self.buffer.get(view.offset()..end))
      .ok_or_else(|| refuse("passes the end of the file"))?;
    let bytes: &[u8] = view_bytes
      .get(accessor.offset()..)
      .ok_or_else(|| refuse("passes the end of its view"))?;
    let stride: usize = view.stride().unwrap_or(accessor.size()).max(accessor.size());
    let is_inside: bool = (accessor.count().saturating_sub(1))
      .checked_mul(stride)
      .and_then(|it| it.checked_add(accessor.size()))
      .is_some_and(|it| accessor.count() == 0 || it <= bytes.len());

    if !is_inside {
      return Err(refuse("passes the end of its view"));
    }

    let size: usize = accessor.size();

    Ok(bytes.chunks(stride).take(accessor.count()).map(move |it| &it[..size]))
  }

  /// Reads one component. Its bytes are as many as `kind` has.
  fn read_number(bytes: &[u8], kind: DataType, is_normalized: bool) -> f32 {
    let (value, limit): (f32, f32) = match kind {
      DataType::I8 => (f32::from(i8::from_le_bytes([bytes[0]])), f32::from(i8::MAX)),
      DataType::U8 => (f32::from(bytes[0]), f32::from(u8::MAX)),
      DataType::I16 => (f32::from(i16::from_le_bytes([bytes[0], bytes[1]])), f32::from(i16::MAX)),
      DataType::U16 => (f32::from(u16::from_le_bytes([bytes[0], bytes[1]])), f32::from(u16::MAX)),
      DataType::U32 => (
        u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f32,
        u32::MAX as f32,
      ),
      DataType::F32 => return f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
    };

    if is_normalized {
      (value / limit).max(-1.0)
    } else {
      value
    }
  }
}
