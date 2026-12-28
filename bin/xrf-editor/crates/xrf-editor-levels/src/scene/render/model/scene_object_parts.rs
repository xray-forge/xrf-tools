use xray_editable_object::EditableObjectFile;

use crate::scene::SceneSurfaceKind;

/// Library object split by surface kind (`SceneSurfaceKinds::split`), each part being the object without the other
/// kinds' faces.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct SceneObjectParts {
  parts: [Option<EditableObjectFile>; SceneSurfaceKind::ALL.len()],
}

impl SceneObjectParts {
  /// Creates the parts of an object that is whole one `kind`.
  pub(crate) fn whole(kind: SceneSurfaceKind, object: EditableObjectFile) -> Self {
    let mut parts: Self = Self::default();

    parts.insert(kind, object);
    parts
  }

  /// Stores `part` as the part of `kind`.
  pub(crate) fn insert(&mut self, kind: SceneSurfaceKind, part: EditableObjectFile) {
    self.parts[kind.get_index()] = Some(part);
  }

  /// Takes the part of `kind`, or `None` when the object has no such face or the part was taken.
  pub(crate) fn take(&mut self, kind: SceneSurfaceKind) -> Option<EditableObjectFile> {
    self.parts[kind.get_index()].take()
  }
}
