use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use xrf_error::{XrfError, XrfResult};

use crate::gltf_buffer_file::GltfBufferFile;
use crate::gltf_container::GltfContainer;
use crate::gltf_content::GltfContent;
use crate::gltf_file::GltfFile;

/// References to put into a glTF file in place of the pictures it holds or names.
///
/// Everything else in the document stays, extra data too. A file with data that the crate does not know how to move is
/// refused.
#[derive(Clone, Debug, Default)]
pub struct GltfImageLinks {
  /// Reference of each image, by its place in the document's list.
  uris: BTreeMap<usize, String>,
}

impl GltfImageLinks {
  const ALIGNMENT: usize = 4;
  /// Start of the names of the extensions by the authors of the format, which name a view by `bufferView` alone.
  const KNOWN_EXTENSIONS: &'static str = "KHR_";

  /// Adds the reference `uri` for the image at `index`.
  pub fn insert(&mut self, index: usize, uri: String) {
    self.uris.insert(index, uri);
  }

  /// Writes the references, and drops the pictures in the file that they replace. A picture beside a reference stays.
  /// `read_beside` is that of [`GltfFile::read`].
  ///
  /// Returns `None` when there is nothing to change. The fields of a changed document are sorted.
  ///
  /// # Errors
  ///
  /// Returns the error of [`GltfFile::read`], or an error when an array is not where the document says or the file holds
  /// data that would be lost.
  pub fn apply(
    &self,
    bytes: &[u8],
    read_beside: impl Fn(&str) -> XrfResult<Vec<u8>>,
  ) -> XrfResult<Option<GltfContent>> {
    let buffer: Vec<u8> = GltfFile::read(bytes, read_beside)?.into_buffer();
    let container: GltfContainer<'_> = GltfContainer::read(bytes)?;
    let mut document: Value = serde_json::from_slice(&container.json)
      .map_err(|error| XrfError::invalid(format!("The glTF document does not read: {error}")))?;
    let Some(dropped) = self.link(&mut document) else {
      return Ok(None);
    };

    if container.has_more {
      return Err(XrfError::invalid(
        "The .glb file has a chunk that the format does not name, which would be lost",
      ));
    }

    let path: Option<String> = container.find_buffer_path()?;

    // The arrays do not move, so what an extension keeps of them stays right.
    if dropped.is_empty() {
      let kept: Option<Vec<u8>> = Some(buffer).filter(|it| path.is_none() && !it.is_empty());

      return GltfContent::write(&document, kept, container.format).map(Some);
    }

    Self::ensure_movable(&document)?;

    let buffer: Vec<u8> = Self::drop_views(&mut document, &buffer, &dropped)?;

    match path {
      Some(path) => Ok(Some(GltfContent {
        buffer: Some(GltfBufferFile { path, bytes: buffer }),
        ..GltfContent::write(&document, None, container.format)?
      })),
      None => GltfContent::write(&document, Some(buffer).filter(|it| !it.is_empty()), container.format).map(Some),
    }
  }

  /// Gives the images their references, and returns the views of the pictures nothing names any more, or `None` when no
  /// image changed.
  fn link(&self, document: &mut Value) -> Option<BTreeSet<usize>> {
    let mut freed: BTreeSet<usize> = BTreeSet::new();
    let mut is_changed: bool = false;

    for (index, image) in Self::list_mut(document, "images").into_iter().flatten().enumerate() {
      let Some((image, uri)) = image.as_object_mut().zip(self.uris.get(&index)) else {
        continue;
      };
      let had: Option<Value> = image.insert(String::from("uri"), Value::from(uri.as_str()));

      if had.as_ref().and_then(Value::as_str) == Some(uri) {
        continue;
      }

      is_changed = true;
      // It names the format of the picture, not that of the file.
      image.remove("mimeType");

      if had.is_none()
        && let Some(view) = image.remove("bufferView")
      {
        freed.extend(Self::read_index(&view));
      }
    }

    let mut used: BTreeSet<usize> = BTreeSet::new();

    Self::visit_views(document, &mut |view| used.extend(Self::read_index(view)));

    is_changed.then(|| freed.difference(&used).copied().collect())
  }

  /// Refuses a file with data that is not found through a `bufferView`, as it would not move with the buffer.
  fn ensure_movable(document: &Value) -> XrfResult {
    let used = document["extensionsUsed"].as_array().into_iter().flatten();
    let foreign: Option<&str> = used
      .filter_map(Value::as_str)
      .find(|it| !it.starts_with(Self::KNOWN_EXTENSIONS));

    if let Some(name) = foreign {
      return Err(XrfError::invalid(format!(
        "The glTF file uses the extension {name}, whose data may not survive a change"
      )));
    }

    let has_own_range: bool = document["bufferViews"]
      .as_array()
      .into_iter()
      .flatten()
      .any(|it| Self::names_buffer(&it["extensions"]));

    if has_own_range {
      return Err(XrfError::invalid(
        "An extension of the glTF file keeps a place in the buffer of its own, which a change would break",
      ));
    }

    Ok(())
  }

  /// Returns whether a value, or one in it, has a buffer of its own.
  fn names_buffer(value: &Value) -> bool {
    match value {
      Value::Array(items) => items.iter().any(Self::names_buffer),
      Value::Object(fields) => fields
        .iter()
        .any(|(name, field)| name == "buffer" || Self::names_buffer(field)),
      Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => false,
    }
  }

  /// Takes views out of the document, and returns the buffer without their bytes.
  fn drop_views(document: &mut Value, buffer: &[u8], dropped: &BTreeSet<usize>) -> XrfResult<Vec<u8>> {
    let mut kept: Vec<u8> = Vec::with_capacity(buffer.len());
    let mut places: BTreeMap<usize, usize> = BTreeMap::new();
    let mut views: Vec<Value> = Vec::new();

    for (index, mut view) in Self::list_mut(document, "bufferViews")
      .map(std::mem::take)
      .into_iter()
      .flatten()
      .enumerate()
    {
      if dropped.contains(&index) {
        continue;
      }

      let read = |name: &str| view.get(name).and_then(Self::read_index);
      let start: usize = read("byteOffset").unwrap_or_default();
      let bytes: &[u8] = read("byteLength")
        .and_then(|it| start.checked_add(it))
        .and_then(|end| buffer.get(start..end))
        .ok_or_else(|| XrfError::invalid(format!("Buffer view {index} passes the end of the file")))?;

      kept.resize(kept.len().next_multiple_of(Self::ALIGNMENT), 0);

      if let Some(view) = view.as_object_mut() {
        view.insert(String::from("byteOffset"), Value::from(kept.len()));
      }

      kept.extend_from_slice(bytes);

      // Views that overlap would each get a copy.
      if kept.len() > buffer.len().next_multiple_of(Self::ALIGNMENT) + index * Self::ALIGNMENT {
        return Err(XrfError::invalid(
          "Buffer views of the glTF file overlap, so a change would make it larger",
        ));
      }

      places.insert(index, views.len());
      views.push(view);
    }

    Self::visit_views(document, &mut |view| {
      if let Some(place) = Self::read_index(view).and_then(|it| places.get(&it)) {
        *view = Value::from(*place);
      }
    });

    // The format forbids an empty list and an empty buffer.
    if views.is_empty() {
      if let Some(document) = document.as_object_mut() {
        document.remove("bufferViews");
        document.remove("buffers");
      }
    } else {
      document["bufferViews"] = Value::from(views);
      document["buffers"][0]["byteLength"] = Value::from(kept.len());
    }

    Ok(kept)
  }

  /// Calls `visit` with every index of a buffer view, wherever in the document it is, but not in extra data.
  fn visit_views(value: &mut Value, visit: &mut impl FnMut(&mut Value)) {
    match value {
      Value::Array(items) => items.iter_mut().for_each(|it| Self::visit_views(it, visit)),
      Value::Object(fields) => {
        for (name, field) in fields {
          match name.as_str() {
            "bufferView" => visit(field),
            "extras" => {}
            _ => Self::visit_views(field, visit),
          }
        }
      }
      Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
    }
  }

  fn list_mut<'a>(document: &'a mut Value, name: &str) -> Option<&'a mut Vec<Value>> {
    document.get_mut(name)?.as_array_mut()
  }

  fn read_index(value: &Value) -> Option<usize> {
    value.as_u64().and_then(|it| usize::try_from(it).ok())
  }
}
