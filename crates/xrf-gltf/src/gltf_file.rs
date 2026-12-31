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

  /// Returns where the picture of an image is, or `None` without one. An image that names a file and holds a picture too
  /// has the file.
  ///
  /// # Errors
  ///
  /// Returns an error when the picture passes the end of the file's buffer.
  pub fn find_image(&self, index: usize) -> XrfResult<Option<GltfImageSource<'_>>> {
    let document: &json::Root = self.document.as_json();
    let Some(image) = document.images.get(index) else {
      return Ok(None);
    };

    if let Some(uri) = &image.uri {
      return Ok(Some(
        parse_uri(uri).map_or(GltfImageSource::Text(uri), GltfImageSource::File),
      ));
    }

    let Some(view) = image.buffer_view.and_then(|it| document.get(it)) else {
      return Ok(None);
    };
    let start: usize = view.byte_offset.map_or(0, |it| it.0 as usize);

    start
      .checked_add(view.byte_length.0 as usize)
      .and_then(|end| self.buffer.get(start..end))
      .map(|it| Some(GltfImageSource::Buffer(it)))
      .ok_or_else(|| XrfError::invalid(format!("Image {index} passes the end of the file")))
  }

  /// Returns the images that have a picture, as [`Self::find_image`] finds it.
  ///
  /// # Errors
  ///
  /// Returns an error when a picture passes the end of the file's buffer.
  pub fn list_images(&self) -> XrfResult<Vec<GltfImage<'_>>> {
    let count: usize = self.document.as_json().images.len();
    let mut images: Vec<GltfImage<'_>> = Vec::with_capacity(count);

    for index in 0..count {
      let Some(source) = self.find_image(index)? else {
        continue;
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
    self.list_runs(accessor).map(drop)
  }

  /// Reads the numbers of an array, element after element, with normalized integers as fractions.
  ///
  /// # Errors
  ///
  /// Returns an error when the array is sparse, has no data, or passes the end of the file's buffer.
  pub fn read_numbers(&self, accessor: &Accessor<'_>) -> XrfResult<Vec<f32>> {
    let runs = self.list_runs(accessor)?;
    // The greatest number of each kind of integer, which is one when they are fractions.
    let (mut numbers, limit): (Vec<f32>, Option<f32>) = match accessor.data_type() {
      DataType::I8 => (
        Self::decode(accessor, runs, |it| i8::from_le_bytes(it).into()),
        Some(i8::MAX.into()),
      ),
      DataType::U8 => (
        Self::decode(accessor, runs, |it| u8::from_le_bytes(it).into()),
        Some(u8::MAX.into()),
      ),
      DataType::I16 => (
        Self::decode(accessor, runs, |it| i16::from_le_bytes(it).into()),
        Some(i16::MAX.into()),
      ),
      DataType::U16 => (
        Self::decode(accessor, runs, |it| u16::from_le_bytes(it).into()),
        Some(u16::MAX.into()),
      ),
      DataType::U32 => (
        Self::decode(accessor, runs, |it| u32::from_le_bytes(it) as f32),
        Some(u32::MAX as f32),
      ),
      DataType::F32 => (Self::decode(accessor, runs, f32::from_le_bytes), None),
    };

    if let Some(limit) = limit.filter(|_| accessor.normalized()) {
      for number in &mut numbers {
        *number = (*number / limit).max(-1.0);
      }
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
    let runs = self.list_runs(accessor)?;

    match accessor.data_type() {
      DataType::U8 => Ok(Self::decode(accessor, runs, |it| u8::from_le_bytes(it).into())),
      DataType::U16 => Ok(Self::decode(accessor, runs, |it| u16::from_le_bytes(it).into())),
      DataType::U32 => Ok(Self::decode(accessor, runs, u32::from_le_bytes)),
      DataType::I8 | DataType::I16 | DataType::F32 => Err(XrfError::invalid(format!(
        "Array {} holds no indices",
        accessor.index()
      ))),
    }
  }

  /// Decodes the components of `accessor`, each `N` bytes of one of `runs`.
  fn decode<'a, const N: usize, T>(
    accessor: &Accessor<'_>,
    runs: impl Iterator<Item = &'a [u8]>,
    read: impl Fn([u8; N]) -> T,
  ) -> Vec<T> {
    // The runs are inside the file, so a length that it does not hold reserves nothing.
    let mut values: Vec<T> = Vec::with_capacity(accessor.count() * accessor.dimensions().multiplicity());

    for run in runs {
      values.extend(run.as_chunks().0.iter().map(|it| read(*it)));
    }

    values
  }

  /// Returns the bytes of an array: all of them at once, or those of each element when others are between them.
  fn list_runs(&self, accessor: &Accessor<'_>) -> XrfResult<impl Iterator<Item = &[u8]>> {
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
    let (size, count): (usize, usize) = (accessor.size(), accessor.count());
    let stride: usize = view.stride().unwrap_or(size).max(size);
    let is_inside: bool = (count.saturating_sub(1))
      .checked_mul(stride)
      .and_then(|it| it.checked_add(size))
      .is_some_and(|it| count == 0 || it <= bytes.len());

    if !is_inside {
      return Err(refuse("passes the end of its view"));
    }

    let (length, stride, runs): (usize, usize, usize) = if stride == size {
      (size * count, (size * count).max(1), 1)
    } else {
      (size, stride, count)
    };

    Ok(bytes.chunks(stride).take(runs).map(move |it| &it[..length]))
  }
}
