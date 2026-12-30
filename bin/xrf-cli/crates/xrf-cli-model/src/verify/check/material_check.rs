use xrf_collections::BTreeSet;
use xrf_gltf::{Document, json};
use xrf_model_definition::HitShapeKind;
use xrf_report::Finding;
use xrf_vfs::XraySearch;

use crate::model_material::ModelMaterial;
use crate::verify::check::checked_model::CheckedModel;
use crate::verify::check::name_list::NameList;
use crate::verify::model_rule::ModelRule;

/// Check of the materials and the pictures of a model.
pub(crate) struct MaterialCheck;

impl MaterialCheck {
  /// Reports parts whose material names no texture of `search`, and pictures inside the file.
  pub(crate) fn check(model: &CheckedModel, search: &XraySearch, findings: &mut Vec<Finding>) {
    let mut unknown: BTreeSet<String> = BTreeSet::new();
    let mut missing: BTreeSet<String> = BTreeSet::new();

    for node in model.get_document().nodes() {
      if CheckedModel::get_name(&node).starts_with(HitShapeKind::PREFIX) {
        continue;
      }

      for part in node.mesh().iter().flat_map(|it| it.primitives()) {
        let material = part.material();

        match material.name().map(|name| (name, ModelMaterial::find_texture(name))) {
          None => {
            unknown.insert(format!("none on {}", CheckedModel::get_name(&node)));
          }
          // The check of the hit shapes reports a shape under another name.
          Some((name, None)) if name.starts_with(HitShapeKind::MATERIAL) => {}
          Some((name, None)) => {
            unknown.insert(String::from(name));
          }
          Some((_, Some(texture))) => {
            if ModelMaterial::locate_texture(search, texture).is_none() {
              missing.insert(String::from(texture));
            }
          }
        }
      }
    }

    if !unknown.is_empty() {
      findings.push(ModelRule::UnknownMaterial.report(format!(
        "it has materials that are not named <texture>\\<shader>: {}",
        NameList(&Vec::from_iter(unknown))
      )));
    }

    if !missing.is_empty() {
      findings.push(ModelRule::MissingTexture.report(format!(
        "textures of its materials are not found: {}",
        NameList(&Vec::from_iter(missing))
      )));
    }

    Self::check_images(model.get_document(), findings);
  }

  /// Reports pictures that are in the file alone. Blender may write a small one beside a reference, which counts as
  /// the reference.
  fn check_images(model: &Document, findings: &mut Vec<Finding>) {
    let document: &json::Root = model.as_json();
    let mut sizes: Vec<u64> = document
      .images
      .iter()
      .filter(|it| it.uri.is_none())
      .filter_map(|it| it.buffer_view.and_then(|it| document.get(it)))
      .map(|it| it.byte_length.0)
      .collect();

    sizes.extend(
      ModelMaterial::list_written_images(model)
        .into_iter()
        .filter_map(|it| document.images[it].uri.as_ref())
        .map(|it| it.len() as u64),
    );

    if !sizes.is_empty() {
      findings.push(ModelRule::EmbeddedImage.report(format!(
        "it holds {} picture(s) of {} in all, which the game does not read. `xrf-cli model link-textures` puts \
         references to the textures back",
        sizes.len(),
        xrf_units::format_bytes(sizes.iter().sum())
      )));
    }
  }
}
