use xrf_collections::{BTreeMap, HashSet};
use xrf_gltf::json::mesh::Semantic;
use xrf_gltf::{Accessor, Node};
use xrf_model_definition::HitShapeKind;
use xrf_report::Finding;

use crate::verify::check::checked_model::CheckedModel;
use crate::verify::check::name_list::NameList;
use crate::verify::model_rule::ModelRule;

/// Check of the hit shapes of a model.
pub(crate) struct ShapeCheck;

impl ShapeCheck {
  /// Largest distance of a point from where its shape has it, as a part of the shape's longest side.
  const TOLERANCE: f32 = 0.01;

  /// Reports hit shapes that are on no bone, or whose mesh is no longer the shape that the name says.
  pub(crate) fn check(model: &CheckedModel<'_>, findings: &mut Vec<Finding>) {
    let mut shapes: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let drawn: HashSet<usize> = model
      .get_document()
      .materials()
      .filter(|it| it.name().is_some_and(|it| it.starts_with(HitShapeKind::MATERIAL)))
      .filter_map(|it| it.index())
      .collect();

    for node in model.get_document().nodes() {
      let name: &str = CheckedModel::get_name(&node);

      if !name.starts_with(HitShapeKind::PREFIX) {
        if Self::is_drawn_with(&node, &drawn) {
          findings.push(ModelRule::BrokenShape.report(format!(
            "{name} has the material of a hit shape, and its name does not start with {}",
            HitShapeKind::PREFIX
          )));
        }

        continue;
      }

      // A bone may have such a name for reasons of its own.
      if model.is_bone(&node) && node.mesh().is_none() {
        continue;
      }

      let Some(kind) = HitShapeKind::find_by_name(name) else {
        findings.push(ModelRule::BrokenShape.report(format!(
          "{name} is no known hit shape: a name starts with hit_box_, hit_sphere_ or hit_cylinder_"
        )));

        continue;
      };

      match model.find_bone_above(&node) {
        Some(bone) => shapes
          .entry(CheckedModel::get_name(&bone))
          .or_default()
          .push(String::from(name)),
        None => findings.push(ModelRule::BrokenShape.report(format!("{name} is under no bone"))),
      }

      if let Err(reason) = Self::check_form(model, &node, kind) {
        findings.push(ModelRule::BrokenShape.report(format!("{name} {reason}")));
      }
    }

    for (bone, names) in shapes.iter().filter(|(_, names)| names.len() > 1) {
      findings.push(ModelRule::DoubledShape.report(format!("{bone} has several hit shapes: {}", NameList(names))));
    }
  }

  /// Returns whether a part of the node's mesh has one of `materials`.
  fn is_drawn_with(node: &Node<'_>, materials: &HashSet<usize>) -> bool {
    node.mesh().is_some_and(|it| {
      it.primitives()
        .any(|it| it.material().index().is_some_and(|it| materials.contains(&it)))
    })
  }

  /// Compares the points of a shape, scaled as its node is, with the shape that fills their bounds.
  ///
  /// # Errors
  ///
  /// Returns what is wrong, phrased with the shape as its subject.
  fn check_form(model: &CheckedModel<'_>, node: &Node<'_>, kind: HitShapeKind) -> Result<(), String> {
    let (_, _, scale): (_, _, [f32; 3]) = node.transform().decomposed();
    let points: Vec<[f32; 3]> = Self::read_points(model, node, scale)?;
    let low: [f32; 3] = points.iter().fold([f32::INFINITY; 3], |low, it| {
      std::array::from_fn(|axis| low[axis].min(it[axis]))
    });
    let high: [f32; 3] = points.iter().fold([f32::NEG_INFINITY; 3], |high, it| {
      std::array::from_fn(|axis| high[axis].max(it[axis]))
    });
    let half: [f32; 3] = std::array::from_fn(|axis| (high[axis] - low[axis]) / 2.0);
    let size: f32 = half.into_iter().fold(0.0, f32::max);

    if !size.is_finite() || size <= 0.0 {
      return Err(String::from("has no size"));
    }

    let is_near = |first: f32, second: f32| (first - second).abs() <= size * Self::TOLERANCE;
    let is_kept: bool = points
      .iter()
      .map(|it| std::array::from_fn(|axis| it[axis] - low[axis].midpoint(high[axis])))
      .all(|[x, y, z]: [f32; 3]| match kind {
        HitShapeKind::Box => is_near(x.abs(), half[0]) && is_near(y.abs(), half[1]) && is_near(z.abs(), half[2]),
        HitShapeKind::Sphere => is_near((x * x + y * y + z * z).sqrt(), half[0]),
        HitShapeKind::Cylinder => {
          let across: f32 = x.hypot(z);

          // An editor may close the ends with a point in the middle.
          is_near(y.abs(), half[1]) && (is_near(across, half[0]) || is_near(across, 0.0))
        }
      });
    let is_round: bool = match kind {
      HitShapeKind::Box => true,
      HitShapeKind::Sphere => is_near(half[0], half[1]) && is_near(half[0], half[2]),
      HitShapeKind::Cylinder => is_near(half[0], half[2]),
    };

    match kind {
      _ if is_kept && is_round => Ok(()),
      HitShapeKind::Box => Err(String::from(
        "is no box any more: move, turn and scale it as an object, and leave its points alone",
      )),
      HitShapeKind::Sphere => Err(String::from("is no sphere any more: scale it evenly, as an object")),
      HitShapeKind::Cylinder => Err(String::from(
        "is no cylinder along its own Y any more: scale it as an object, X and Z alike",
      )),
    }
  }

  /// Reads every point of a node's mesh, each axis times `scale`.
  fn read_points(model: &CheckedModel<'_>, node: &Node<'_>, scale: [f32; 3]) -> Result<Vec<[f32; 3]>, String> {
    let mut points: Vec<[f32; 3]> = Vec::new();

    for part in node.mesh().iter().flat_map(|it| it.primitives()) {
      let positions: Accessor<'_> = part
        .get(&Semantic::Positions)
        .ok_or_else(|| String::from("has a part without points"))?;
      let numbers: Vec<f32> = model
        .file
        .read_numbers(&positions)
        .map_err(|error| format!("does not read: {error}"))?;

      points.extend(
        numbers
          .as_chunks::<3>()
          .0
          .iter()
          .map(|it| std::array::from_fn(|axis| it[axis] * scale[axis])),
      );
    }

    if points.is_empty() {
      return Err(String::from("has no mesh"));
    }

    Ok(points)
  }
}
