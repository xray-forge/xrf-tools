use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_gltf::Material;
use xrf_model_definition::HitShapeKind;
use xrf_model_gltf_import::{GltfMaterialName, ModelImageReference};
use xrf_report::Finding;
use xrf_vfs::XraySearch;

use crate::model_material::ModelMaterial;
use crate::model_picture::ModelPicture;
use crate::model_picture_source::ModelPictureSource;
use crate::texture_match::TextureMatch;
use crate::verify::check::checked_model::CheckedModel;
use crate::verify::check::name_list::NameList;
use crate::verify::model_rule::ModelRule;

/// Check of the materials and the pictures of a model.
pub(crate) struct MaterialCheck;

impl MaterialCheck {
  /// Extension of glTF that places a texture on its UV map.
  const TRANSFORM: &'static str = "KHR_texture_transform";

  /// Reports textures of materials that `search` does not have, and pictures inside the file or beside it that are not
  /// drawn or need not be there.
  ///
  /// # Errors
  ///
  /// Returns an error when a picture passes the end of the file's buffer.
  pub(crate) fn check(model: &CheckedModel<'_>, search: &XraySearch, findings: &mut Vec<Finding>) -> XrfResult {
    let pictures: Vec<ModelPicture<'_>> = ModelPicture::list(model.source, &model.file, search)?;
    let drawn: BTreeSet<usize> = pictures.iter().filter(|it| it.is_drawn()).map(|it| it.index).collect();
    let has_picture = |material: &Material<'_>| {
      material
        .pbr_metallic_roughness()
        .base_color_texture()
        .is_some_and(|it| drawn.contains(&it.texture().source().index()))
    };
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
          .map(|it| it.material())
          .filter(|it| !has_picture(it))
          .filter_map(|it| it.name())
          .filter_map(GltfMaterialName::find_texture)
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

    Self::check_transforms(model, findings);
    Self::check_pictures(search, &pictures, findings);

    Ok(())
  }

  /// Reports materials that place their texture on the UV map, be it a picture or a reference to a texture.
  fn check_transforms(model: &CheckedModel<'_>, findings: &mut Vec<Finding>) {
    let moved: Vec<String> = model
      .get_document()
      .materials()
      .filter(|it| {
        it.pbr_metallic_roughness()
          .base_color_texture()
          .is_some_and(|it| it.extension_value(Self::TRANSFORM).is_some())
      })
      .map(|it| String::from(it.name().unwrap_or("a material without a name")))
      .collect();

    if !moved.is_empty() {
      findings.push(ModelRule::TextureTransform.report(format!(
        "the texture of {} is moved, turned or scaled on its UV map by {}, which the game does not do. Change the UV map \
         instead",
        NameList(&moved),
        Self::TRANSFORM
      )));
    }
  }

  /// Reports the pictures of the file that do not decode, that the game does not draw, and that are copies of textures.
  fn check_pictures(search: &XraySearch, pictures: &[ModelPicture<'_>], findings: &mut Vec<Finding>) {
    let textures: TextureMatch<'_> = TextureMatch { search };
    let mut copies: Vec<u64> = Vec::new();
    let mut unused: Vec<u64> = Vec::new();

    for picture in pictures {
      // Without its picture a material is drawn with its texture.
      if matches!(picture.source, ModelPictureSource::Lost) {
        continue;
      }

      if !picture.is_drawn() {
        unused.push(picture.read_size(search));
      } else if textures.find(picture).is_ok() {
        copies.push(picture.read_size(search));
      } else if let Err(error) = picture
        .read(search)
        .and_then(|it| ModelImageReference::decode(&it).map_err(|error| format!("does not decode: {error}")))
      {
        findings.push(ModelRule::UnreadableImage.report(format!(
          "picture {} of {} {error}",
          picture.index,
          picture.materials.join(", ")
        )));
      }
    }

    if !copies.is_empty() {
      findings.push(ModelRule::EmbeddedImage.report(format!(
        "an export put copies of {} texture(s) of {} in all into it or beside it. `xrf-cli model link-textures` puts \
         references to the textures back",
        copies.len(),
        xrf_units::format_bytes(copies.iter().sum())
      )));
    }

    if !unused.is_empty() {
      findings.push(ModelRule::UnusedImage.report(format!(
        "{} picture(s) of {} in all are not drawn, as they are the base colour of no material, written as text or named by \
         no path",
        unused.len(),
        xrf_units::format_bytes(unused.iter().sum())
      )));
    }
  }
}
