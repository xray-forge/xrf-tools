use xray_ogf::OgfSkeleton;
use xrf_collections::{BTreeMap, BTreeSet};
use xrf_error::{XrfError, XrfResult};
use xrf_game_weapons::{HandsMotions, HudMotion};
use xrf_ltx::Ltx;
use xrf_ltx_project::LtxProject;
use xrf_vfs::{XrayAsset, XrayAssetType, XraySearch};
use xrf_visual::{VisualDependencies, VisualMotions};

use crate::visual::visual_user_data::VisualUserData;

/// Names of the motions that X-Ray's first-person models play, by the model as the configs name it.
///
/// Read from X-Ray's files alone, whatever model of ours stands for one, so that an import depends on its source only.
#[derive(Debug, Default)]
pub(crate) struct HudModelMotions {
  /// Names of each model, in lowercase; the reason they do not all read otherwise.
  models: BTreeMap<String, Result<BTreeSet<String>, String>>,
}

impl HudModelMotions {
  /// Key of a hud section that names its model.
  pub(crate) const MODEL_KEY: &'static str = "item_visual";

  /// Reads the motions of every model that a section of `system` names, from the tree of `project`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched for models.
  pub(crate) fn read_all(project: &LtxProject, system: &Ltx) -> XrfResult<Self> {
    let search: XraySearch = project.search().clone().with_prefix(VisualUserData::MESHES_DIRECTORY)?;
    let names: BTreeSet<&str> = system
      .iter()
      .filter_map(|(_, section)| section.get(Self::MODEL_KEY))
      .filter(|name| !name.is_empty())
      .collect();
    let models: BTreeMap<String, Result<BTreeSet<String>, String>> = names
      .into_iter()
      .map(|name| {
        (
          String::from(name),
          Self::read(&search, name).map_err(|error| error.to_string()),
        )
      })
      .collect();

    Ok(Self { models })
  }

  /// Reads the names of the motions of `model`, with those of the animation files it names.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree has no such model, or it or one of its animation files does not read. A part of
  /// the names would tell of motions it lacks that it has.
  fn read(search: &XraySearch, model: &str) -> XrfResult<BTreeSet<String>> {
    let asset: XrayAsset = search
      .resolve(XrayAssetType::Ogf, model)?
      .into_asset()
      .ok_or_else(|| XrfError::not_found(format!("no model '{model}'")))?;
    let skeleton: OgfSkeleton = OgfSkeleton::read_from_bytes(search.read_asset(&asset)?)?;
    let motions: VisualMotions =
      VisualMotions::of_skeleton(&skeleton).ok_or_else(|| XrfError::not_found(format!("'{model}' has no bones")))?;

    Ok(
      motions
        .read_names(search, &VisualDependencies::resolve_motions(&skeleton, search))?
        .into_iter()
        .map(|name| name.to_lowercase())
        .collect(),
    )
  }

  /// Returns why the motions of `model` do not all read; `None` when they do.
  pub(crate) fn find_error(&self, model: &str) -> Option<&str> {
    self.models.get(model)?.as_ref().err().map(String::as_str)
  }

  /// Returns whether `model` plays its idle motion where the hands play `motion`, since it has none of the name, nor a
  /// variant of it; `false` for a model whose motions do not all read.
  pub(crate) fn is_idle_during(&self, model: &str, motion: &str) -> bool {
    self
      .models
      .get(model)
      .and_then(|names| names.as_ref().ok())
      .is_some_and(|names| {
        names.contains(HudMotion::ITEM_FALLBACK)
          && !HandsMotions::list_variants(motion).any(|name| names.contains(&name))
      })
  }
}
