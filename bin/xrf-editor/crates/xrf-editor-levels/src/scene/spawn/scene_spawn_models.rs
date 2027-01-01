use xray_editable_level::{
  EditableSpawnPointKind, EditableSpawnPointObject, EditableToolObjects, EditableToolObjectsRead,
};
use xray_level_rawdata::LevelSpawnDataFields;
use xrf_level_source::SpawnVisualReader;

use crate::scene::{SceneObjectId, SceneSpawnModel, SceneToolKind, SelectedScene};

/// Spawn points drawn as their entities' models, as the SDK's editor draws them: those whose packet names a visual
/// found in the scene's game data.
///
/// The others keep their icon, as does one whose visual has nothing to draw.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SceneSpawnModels {
  /// Spawn points whose visual was found, in spawn point order.
  pub objects: Vec<SceneSpawnModel>,
}

impl SceneSpawnModels {
  /// Reads the spawn points of `scene` whose packet names a visual `reader` finds.
  ///
  /// Empty when the scene has no game data or its spawn points do not read, which `SceneObjectsPart` reports.
  pub(crate) fn read(scene: &SelectedScene, reader: &SpawnVisualReader) -> Self {
    xrf_profiler::scope!("scene spawn models");

    if scene.game.roots.is_empty() {
      return Self::default();
    }

    let Ok(EditableToolObjectsRead { objects: read, .. }) =
      EditableToolObjects::<EditableSpawnPointObject>::read_keeping_members(&scene.scene, scene.guid)
    else {
      return Self::default();
    };
    let mut models: Self = Self::default();

    for (index, point) in read.iter_indexed() {
      let EditableSpawnPointKind::Entity { data, .. } = &point.kind else {
        continue;
      };
      // The build refuses a packet that does not read; here the spawn point keeps its icon.
      let Ok(Some(visual)) = LevelSpawnDataFields::read_visual(data) else {
        continue;
      };

      if reader.get_files().is_found(&visual) {
        models.objects.push(SceneSpawnModel {
          id: SceneObjectId {
            tool: SceneToolKind::Spawn,
            index,
          },
          is_drawn: reader.is_drawable(&visual),
          visual,
          transform: point.object.transform,
        });
      }
    }

    models
  }

  /// Returns the spawn point at `index`, or `None` when no visual was found for it.
  pub(crate) fn find(&self, index: u32) -> Option<&SceneSpawnModel> {
    self
      .objects
      .binary_search_by_key(&index, |model| model.id.index)
      .ok()
      .map(|found| &self.objects[found])
  }

  /// Returns the first spawn point drawn as the renderer's model `name`; the others share its model.
  pub(crate) fn find_model(&self, name: &str) -> Option<&SceneSpawnModel> {
    self.objects.iter().find(|model| model.get_model_name() == name)
  }
}
