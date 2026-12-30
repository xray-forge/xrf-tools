use std::borrow::Cow;
use std::fmt::Display;

use gltf::accessor::DataType;
use gltf::buffer::Source;
use gltf::json::validation::Checked;
use gltf::{Accessor, Document, json};
use xrf_error::{XrfError, XrfResult};

use crate::embedded_image::EmbeddedImage;
use crate::glb_container::GlbContainer;

/// Document of a `.glb` whose references are checked, with its buffer.
pub struct GlbFile {
  document: Document,
  buffer: Vec<u8>,
}

impl GlbFile {
  /// Reads a file that holds all of its arrays itself. An image may still be a file of its own.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are no `.glb`, its document breaks the format or needs an extension, or an array is
  /// in another file.
  pub fn read(glb: &[u8]) -> XrfResult<Self> {
    let container: GlbContainer<'_> = GlbContainer::read(glb)?;
    let refuse = |error: &dyn Display| XrfError::invalid(format!("The glTF file does not read: {error}"));
    let root: json::Root = json::Root::from_slice(&container.glb.json).map_err(|error| refuse(&error))?;

    Self::ensure_checkable(&root)?;

    let document: Document = Document::from_json(root).map_err(|error| refuse(&error))?;

    if document
      .buffers()
      .any(|it| it.index() != 0 || matches!(it.source(), Source::Uri(_)))
    {
      return Err(XrfError::invalid("The glTF file keeps its arrays in another file"));
    }

    Ok(Self {
      document,
      buffer: container.glb.bin.map(Cow::into_owned).unwrap_or_default(),
    })
  }

  /// Returns the document, whose references all lead somewhere.
  pub fn get_document(&self) -> &Document {
    &self.document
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

  /// Returns the pictures that are in the file alone. One beside a reference is not listed, as the reference counts.
  ///
  /// # Errors
  ///
  /// Returns an error when a picture passes the end of the file's buffer.
  pub fn list_embedded_images(&self) -> XrfResult<Vec<EmbeddedImage<'_>>> {
    let document: &json::Root = self.document.as_json();
    let mut images: Vec<EmbeddedImage<'_>> = Vec::new();

    for (index, image) in document.images.iter().enumerate() {
      let Some(view) = image
        .buffer_view
        .filter(|_| image.uri.is_none())
        .and_then(|it| document.get(it))
      else {
        continue;
      };
      let start: usize = view.byte_offset.map_or(0, |it| it.0 as usize);
      let bytes: &[u8] = start
        .checked_add(view.byte_length.0 as usize)
        .and_then(|end| self.buffer.get(start..end))
        .ok_or_else(|| XrfError::invalid(format!("Image {index} passes the end of the file")))?;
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
      images.push(EmbeddedImage {
        index,
        bytes,
        materials,
      });
    }

    Ok(images)
  }

  /// Reads the numbers of an array, element after element, with normalized integers as fractions.
  ///
  /// # Errors
  ///
  /// Returns an error when the array is sparse, has no data, or passes the end of the file's buffer.
  pub fn read_numbers(&self, accessor: &Accessor<'_>) -> XrfResult<Vec<f32>> {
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

    let kind: DataType = accessor.data_type();
    let is_normalized: bool = accessor.normalized();
    let mut numbers: Vec<f32> = Vec::with_capacity(accessor.count() * accessor.dimensions().multiplicity());

    for element in bytes.chunks(stride).take(accessor.count()) {
      numbers.extend(
        element[..accessor.size()]
          .chunks_exact(kind.size())
          .map(|it| Self::read_number(it, kind, is_normalized)),
      );
    }

    Ok(numbers)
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
