use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_model_definition::HitShapeKind;
use xrf_model_gltf_import::GltfMaterialName;
use xrf_report::Finding;
use xrf_vfs::XraySearch;

use crate::model_material::ModelMaterial;
use crate::model_picture::ModelPicture;
use crate::model_picture_source::ModelPictureSource;
use crate::verify::check::checked_model::CheckedModel;
use crate::verify::check::name_list::NameList;
use crate::verify::model_rule::ModelRule;

/// Check of the materials and the pictures of a model.
pub(crate) struct MaterialCheck;

impl MaterialCheck {
  /// Reports textures of materials that `search` does not have, and pictures inside the file or beside it.
  ///
  /// # Errors
  ///
  /// Returns an error when a picture passes the end of the file's buffer.
  pub(crate) fn check(model: &CheckedModel<'_>, search: &XraySearch, findings: &mut Vec<Finding>) -> XrfResult {
    let mut missing: BTreeSet<String> = BTreeSet::new();

    for node in model.get_document().nodes() {
      if CheckedModel::get_name(&node).starts_with(HitShapeKind::PREFIX) {
        continue;
      }

      // A material that names no texture is refused by the game itself.
      missing.extend(
        node
          .mesh()
          .iter()
          .flat_map(|it| it.primitives())
          .filter_map(|it| it.material().name().and_then(GltfMaterialName::find_texture))
          .filter(|it| ModelMaterial::locate_texture(search, it).is_none())
          .map(String::from),
      );
    }

    if !missing.is_empty() {
      findings.push(ModelRule::MissingTexture.report(format!(
        "textures of its materials are not found: {}",
        NameList(&Vec::from_iter(missing))
      )));
    }

    Self::check_pictures(model, findings)
  }

  /// Reports pictures that are in the file or beside it, and no textures of the game data.
  fn check_pictures(model: &CheckedModel<'_>, findings: &mut Vec<Finding>) -> XrfResult {
    let mut sizes: Vec<u64> = Vec::new();

    for picture in ModelPicture::list(model.source, &model.file)? {
      match picture.source {
        ModelPictureSource::Inside(bytes) => sizes.push(bytes.len() as u64),
        ModelPictureSource::Text(text) => sizes.push(text.len() as u64),
        ModelPictureSource::Beside(path) => sizes.push(xrf_fs::metadata(model.source.locate_beside(&path))?.len()),
        ModelPictureSource::Lost => {}
      }
    }

    if !sizes.is_empty() {
      findings.push(ModelRule::EmbeddedImage.report(format!(
        "an export put {} picture(s) of {} in all into it or beside it, which the game does not read. `xrf-cli model \
         link-textures` puts references to the textures back",
        sizes.len(),
        xrf_units::format_bytes(sizes.iter().sum())
      )));
    }

    Ok(())
  }
}
