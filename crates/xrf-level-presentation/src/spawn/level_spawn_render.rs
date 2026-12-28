use xrf_collections::HashMap;
use xrf_level_source::LevelSpawn;
use xrf_ltx::Ltx;
use xrf_renderer_contract::{RenderLevelSpawn, RenderSpawnObject};
use xrf_visual::VisualTransform;

use crate::spawn::LevelSpawnCategory;

/// Conversion of a level's spawn for the renderer.
pub(crate) struct LevelSpawnRender;

impl LevelSpawnRender {
  /// Returns the drawn objects of `spawn` in spawn order, with each visual listed once and detector-hidden artefacts
  /// marked from `sections`.
  pub(crate) fn get(spawn: &LevelSpawn, sections: Option<&Ltx>) -> RenderLevelSpawn {
    let mut visuals: Vec<String> = Vec::new();
    let mut indices: HashMap<&str, u32> = HashMap::new();
    let mut objects: Vec<RenderSpawnObject> = Vec::new();

    for (index, object) in spawn.objects.iter().enumerate() {
      let Some((category, name)) = LevelSpawnCategory::get_drawn_visual(object) else {
        continue;
      };
      let visual: u32 = *indices.entry(name).or_insert_with(|| {
        visuals.push(name.to_owned());

        (visuals.len() - 1) as u32
      });

      objects.push(RenderSpawnObject {
        index: index as u32,
        group: category.get_group(
          &object.inherited.get_class(),
          spawn.get_release(index),
          sections.and_then(|sections| sections.section(&object.header.section)),
        ),
        visual,
        transform: VisualTransform::of_spawn(&object.header.position, &object.header.direction).to_matrix(),
      });
    }

    RenderLevelSpawn {
      objects,
      visuals,
      detail: 0.0,
    }
  }
}
