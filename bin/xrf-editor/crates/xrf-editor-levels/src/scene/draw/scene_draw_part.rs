use std::sync::Arc;

use xray_editable_object::EditableObjectFile;
use xrf_collections::HashMap;
use xrf_editor_core::session::{SessionPart, SessionPartId, SessionSnapshot};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Sphere};
use xrf_vfs::XraySearch;
use xrf_visual::convert_declared_bounds;

use crate::scene::{
  SceneDraw, SceneDrawDescription, SceneDrawFinding, SceneDrawFindingKind, SceneDrawnObject, SceneDrawnObjects,
  SceneDrawnObjectsPart, SelectedScene,
};

/// Change event name for a stale scene draw description.
#[cfg_attr(feature = "typescript-bindings", xrf_ipc::constant)]
pub(crate) const SCENE_DRAW_PART: &str = "sceneDraw";

/// Positions of a scene's drawn objects, and the objects not drawn, read on first use.
///
/// Every `.object` lookup and read is recorded, so an `.object` added, removed or changed makes this part stale and not
/// the scene.
pub(crate) struct SceneDrawPart;

impl SessionPart for SceneDrawPart {
  type Value = Arc<SceneDraw>;

  const NAME: &'static str = SCENE_DRAW_PART;

  const DEPENDENCIES: &'static [SessionPartId] = &[SessionPartId::of::<SceneDrawnObjectsPart>()];
}

impl SceneDrawPart {
  /// Returns the open scene's draw, read on first use and kept. `objects` is a search of the scene's objects roots.
  pub(crate) fn get(current: &SessionSnapshot<SelectedScene>, objects: &XraySearch) -> Arc<SceneDraw> {
    current.parts.get_or_record::<Self>(objects, |objects| {
      Arc::new(Self::read(&SceneDrawnObjectsPart::get(current, objects), objects))
    })
  }

  /// Measures the extent and the spheres of the `drawn` objects, and collects the objects not drawn.
  ///
  /// Mesh boxes are placed as `CSceneObject::GetBox` places them. Each library object is read once, without compiling
  /// it.
  fn read(drawn: &SceneDrawnObjects, objects: &XraySearch) -> SceneDraw {
    xrf_profiler::scope!("scene draw");

    let mut boxes: HashMap<&str, XrfResult<Option<Aabb>>> = HashMap::new();
    let mut bounds: Option<Aabb> = None;
    let mut spheres: HashMap<u32, Sphere> = HashMap::new();
    let mut findings: Vec<SceneDrawFinding> = drawn.findings.clone();

    for object in &drawn.objects {
      let read: &XrfResult<Option<Aabb>> = boxes
        .entry(object.reference.as_str())
        .or_insert_with(|| Self::read_box(objects, object));

      match read {
        Ok(Some(object_box)) => {
          let placed: Aabb = object_box.transform(&object.transform.to_matrix());

          spheres.insert(
            object.id.index,
            convert_declared_bounds(&placed, &placed.get_bounding_sphere()).bounding_sphere,
          );

          match &mut bounds {
            Some(bounds) => bounds.include_box(&placed),
            None => bounds = Some(placed),
          }
        }
        Ok(None) => {}
        Err(error) => findings.push(SceneDrawFinding {
          object: object.id.clone(),
          reference: object.reference.clone(),
          kind: SceneDrawFindingKind::Unreadable,
          message: format!("Library object '{}' does not read: {error}", object.logical_path),
        }),
      }
    }

    findings.sort_by_key(|finding| finding.object.index);

    SceneDraw {
      description: Arc::new(SceneDrawDescription {
        bounds: bounds.map(|bounds| convert_declared_bounds(&bounds, &bounds.get_bounding_sphere())),
        findings,
      }),
      spheres,
    }
  }

  /// Reads the union of a library object's mesh boxes, in its own space, or `None` for an object with no mesh.
  fn read_box(objects: &XraySearch, object: &SceneDrawnObject) -> XrfResult<Option<Aabb>> {
    let file: EditableObjectFile = objects
      .read(&object.logical_path)
      .and_then(EditableObjectFile::read_from_bytes)?;

    Ok(
      file
        .meshes
        .iter()
        .flatten()
        .map(|mesh| mesh.bounds)
        .reduce(|mut held, bounds| {
          held.include_box(&bounds);
          held
        }),
    )
  }
}
