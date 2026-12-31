use serde::Serialize;
use xrf_error::XrfResult;
use xrf_gltf::{Document, GltfFile};
use xrf_model_definition::HitShapeKind;
use xrf_model_gltf_import::PlacedNode;

use crate::info::model_clip_report::ModelClipReport;
use crate::info::model_material_report::ModelMaterialReport;
use crate::info::model_node_report::ModelNodeReport;
use crate::info::model_nodes::ModelNodes;
use crate::info::model_part_report::ModelPartReport;

/// Contents of a glTF model. All but the bones are in the order of their names, since an editor reorders them.
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelInfoReport {
  /// Program that wrote the file.
  pub(crate) generator: Option<String>,
  pub(crate) parts: Vec<ModelPartReport>,
  pub(crate) materials: Vec<ModelMaterialReport>,
  /// Bones, each before those under it.
  pub(crate) bones: Vec<ModelNodeReport>,
  pub(crate) hit_shapes: Vec<ModelPartReport>,
  /// Nodes that are no bones and have no mesh.
  pub(crate) other_nodes: Vec<ModelNodeReport>,
  pub(crate) clips: Vec<ModelClipReport>,
}

impl ModelInfoReport {
  /// Reads what is in `file`, also when the game would refuse it.
  ///
  /// # Errors
  ///
  /// Returns an error when an array does not read, or a node is in the scene twice.
  pub(crate) fn read(file: &GltfFile) -> XrfResult<Self> {
    let document: &Document = file.get_document();
    let nodes: ModelNodes<'_> = ModelNodes::read(document)?;
    let mut report: Self = Self {
      generator: document.as_json().asset.generator.clone(),
      bones: nodes.list_bones(),
      other_nodes: nodes.list_others(),
      ..Self::default()
    };

    for place in nodes.list_meshes() {
      let placed: &PlacedNode<'_> = nodes.get(place);
      let parts: &mut Vec<ModelPartReport> = if placed.get_name().starts_with(HitShapeKind::PREFIX) {
        &mut report.hit_shapes
      } else {
        &mut report.parts
      };

      for part in placed.node.mesh().iter().flat_map(|it| it.primitives()) {
        parts.push(ModelPartReport::read(file, placed, nodes.find_bone_name(place), &part)?);
      }
    }

    for material in document.materials() {
      report.materials.push(ModelMaterialReport::read(file, &material)?);
    }

    for clip in document.animations() {
      report.clips.push(ModelClipReport::read(file, &clip)?);
    }

    // Those of one name are ordered by their lines, as an editor reorders them too.
    report
      .parts
      .sort_by_cached_key(|it| (it.material.clone(), it.node.clone(), it.format_lines()));
    report
      .hit_shapes
      .sort_by_cached_key(|it| (it.node.clone(), it.format_shape()));
    report
      .materials
      .sort_by_cached_key(|it| (it.name.clone(), it.format_line()));
    report
      .other_nodes
      .sort_by_cached_key(|it| (it.name.clone(), it.format_other()));
    report
      .clips
      .sort_by_cached_key(|it| (it.name.clone(), it.format_line()));

    Ok(report)
  }

  /// Formats the report as lines, with a section for each kind of thing that the file has.
  pub(crate) fn format_lines(&self) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut add = |title: String, section: Vec<String>| {
      if !section.is_empty() {
        lines.push(title);
        lines.extend(section.iter().map(|it| Self::escape_line(it)));
      }
    };

    add(
      String::from("Written by"),
      self.generator.iter().map(|it| format!("  {it}")).collect(),
    );
    add(
      format!("Parts: {}", self.parts.len()),
      self.parts.iter().flat_map(ModelPartReport::format_lines).collect(),
    );
    add(
      format!("Materials: {}", self.materials.len()),
      self.materials.iter().map(ModelMaterialReport::format_line).collect(),
    );
    add(
      format!("Bones: {}", self.bones.len()),
      self.bones.iter().map(ModelNodeReport::format_bone).collect(),
    );
    add(
      format!("Hit shapes: {}", self.hit_shapes.len()),
      self.hit_shapes.iter().map(ModelPartReport::format_shape).collect(),
    );
    add(
      format!("Other nodes: {}", self.other_nodes.len()),
      self.other_nodes.iter().map(ModelNodeReport::format_other).collect(),
    );
    add(
      format!("Clips: {}", self.clips.len()),
      self.clips.iter().map(ModelClipReport::format_line).collect(),
    );

    lines
  }

  /// Escapes the control characters of a line, which the names in it may have, so that it stays one line.
  fn escape_line(line: &str) -> String {
    line
      .chars()
      .map(|it| {
        if it.is_control() {
          it.escape_default().to_string()
        } else {
          String::from(it)
        }
      })
      .collect()
  }
}
