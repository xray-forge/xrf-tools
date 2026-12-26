use std::sync::Arc;

use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::session::SessionSnapshot;
use xrf_math::Sphere;
use xrf_vfs::XraySearch;

use crate::scene::{
  SceneDrawPart, SceneHelpersPart, SceneObjectId, SceneSpawnModel, SceneSpawnModels, SceneSpawnModelsPart,
  SceneSpawnVisualsPart, SceneToolKind, SelectedScene,
};

/// Finds the sphere a camera frames a scene object by, from the parts of the scene session.
pub(crate) struct SceneObjectSphere;

impl SceneObjectSphere {
  /// Returns the sphere around `object` as drawn, in renderer space, or `None` for one not drawn, such as a sector or a
  /// group.
  ///
  /// It surrounds a scene object's placed box, a spawn model's placed declared box, or the extent of a helper. A spawn
  /// point whose model does not read is located by its helper.
  ///
  /// # Errors
  ///
  /// Returns an error when the scene's objects roots or game data cannot be searched.
  pub(crate) fn locate(
    current: &SessionSnapshot<SelectedScene>,
    assets: &AssetMountState,
    object: &SceneObjectId,
  ) -> TauriResult<Option<Sphere>> {
    if object.tool == SceneToolKind::SceneObject {
      return Ok(SceneDrawPart::get(current, &assets.search(&current.objects_roots)?).find_sphere(object.index));
    }

    let game: XraySearch = assets.search(&current.game.roots)?;

    if object.tool == SceneToolKind::Spawn
      && let Some(sphere) = Self::locate_model(current, &game, object.index)
    {
      return Ok(Some(sphere));
    }

    Ok(SceneHelpersPart::get(current, &game).find_sphere(object))
  }

  /// Returns the sphere around the placed model of the spawn point at `index`, or `None` when it has no model or the
  /// model does not read.
  fn locate_model(current: &SessionSnapshot<SelectedScene>, game: &XraySearch, index: u32) -> Option<Sphere> {
    let models: Arc<SceneSpawnModels> = SceneSpawnModelsPart::get(current, game);
    let model: &SceneSpawnModel = models.find(index)?;

    SceneSpawnVisualsPart::with_reader(current, game, |reader| reader.get(&model.visual))
      .ok()
      .map(|visual| model.place_bounds(&visual.package.description.declared_bounds))
  }
}
