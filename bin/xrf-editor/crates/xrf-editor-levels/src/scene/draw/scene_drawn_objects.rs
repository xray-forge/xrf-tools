use xray_editable_level::{EditableSceneObject, EditableToolObjects, EditableToolObjectsRead};
use xrf_vfs::XraySearch;

use crate::scene::{
  SceneDrawFinding, SceneDrawFindingKind, SceneDrawnObject, SceneObjectId, SceneToolKind, SelectedScene,
};

/// Scene objects whose library object was found in the objects roots, and a finding for each of the others.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SceneDrawnObjects {
  /// Scene objects whose `.object` was found, in the scene's object order.
  pub objects: Vec<SceneDrawnObject>,
  /// Scene objects whose `.object` was not found, in the same order.
  pub findings: Vec<SceneDrawFinding>,
}

impl SceneDrawnObjects {
  /// Looks up the `.object` of every scene object through `objects`, in editor load order with group members first.
  ///
  /// Empty when the group members do not read, and only the members when the tool's own part does not.
  /// `SceneObjectsPart` reports both.
  pub(crate) fn read(scene: &SelectedScene, objects: &XraySearch) -> Self {
    let Ok(EditableToolObjectsRead { objects: read, .. }) =
      EditableToolObjects::<EditableSceneObject>::read_keeping_members(&scene.scene, scene.guid)
    else {
      return Self::default();
    };
    let mut drawn: Self = Self::default();

    for (object, index) in read.into_part().objects.into_iter().zip(0u32..) {
      let id: SceneObjectId = SceneObjectId {
        tool: SceneToolKind::SceneObject,
        index,
      };
      let path: String = SceneDrawnObject::format_object_path(&object);

      match objects.find(&path) {
        Ok(Some(asset)) => drawn.objects.push(SceneDrawnObject {
          id,
          reference: object.reference,
          transform: object.object.transform,
          logical_path: asset.get_logical_path().as_str().to_owned(),
        }),
        Ok(None) => drawn.findings.push(SceneDrawFinding {
          object: id,
          reference: object.reference,
          kind: SceneDrawFindingKind::Missing,
          message: format!("Library object '{path}' is not in the scene's objects roots"),
        }),
        Err(error) => drawn.findings.push(SceneDrawFinding {
          object: id,
          reference: object.reference,
          kind: SceneDrawFindingKind::Missing,
          message: format!("Library object '{path}' cannot be looked for: {error}"),
        }),
      }
    }

    drawn
  }

  /// Returns the first scene object that places the library object `reference`; the others share its model.
  pub(crate) fn find(&self, reference: &str) -> Option<&SceneDrawnObject> {
    self.objects.iter().find(|object| object.reference == reference)
  }
}
