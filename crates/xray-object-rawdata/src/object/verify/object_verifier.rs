use std::fmt::Debug;
use std::time::{Duration, Instant};

use xray_editable_object::EditableObjectFile;
use xray_ogf::{OgfBoneIkData, OgfFile, OgfJointIkData, OgfModelType};
use xray_skeleton::{SkeletonMotionBank, SkeletonMotionDefinition, SkeletonMotionPayload};
use xrf_error::XrfResult;
use xrf_math::{Affine3d, Vector3d};

use crate::object::compile::object_compile_options::ObjectCompileOptions;
use crate::object::compile::object_compile_source::ObjectCompileSource;
use crate::object::compile::object_compiler::ObjectCompiler;
use crate::object::verify::motion_drift::MotionDrift;
use crate::object::verify::object_geometry_stats::ObjectGeometryStats;
use crate::object::verify::object_verification::ObjectVerification;
use crate::object::verify::ogf_material_comparison::OgfMaterialComparison;
use crate::object::verify::ogf_material_geometry::OgfMaterialGeometry;
use crate::object::verify::placed_face_grid::PlacedFaceGrid;

/// Compiles an object and compares the OGF with one it should stand in for, by what the engine reads.
///
/// The model, the skeleton with its physics, the motions and the geometry are compared. The order of children, vertices
/// and triangles, tangents, bone boxes and authoring stamps are left out, since the engine draws either alike. Children
/// drawn from detail levels are only counted ([`ObjectVerification::is_drawn_whole`]).
pub struct ObjectVerifier;

impl ObjectVerifier {
  /// Difference within which header bounds are the same.
  const BOUNDS_TOLERANCE: f32 = 1e-4;

  /// Compiles `object` with `options` and compares it with `reference`.
  ///
  /// # Errors
  ///
  /// Returns an error where the compile does, or where its OGF does not read back.
  pub fn verify(
    object: &EditableObjectFile,
    options: &ObjectCompileOptions,
    reference: &OgfFile,
  ) -> XrfResult<ObjectVerification> {
    let compiled: OgfFile = OgfFile::read_from_bytes(
      ObjectCompiler::compile_with(
        object,
        &ObjectCompileSource {
          source_file: String::new(),
          convertor: String::new(),
          built_at: 0,
        },
        options,
      )?
      .bytes,
    )?;

    Ok(Self::compare(&compiled, reference))
  }

  /// Compares `compiled` with `reference`, each area timed.
  pub fn compare(compiled: &OgfFile, reference: &OgfFile) -> ObjectVerification {
    let mut verification: ObjectVerification = ObjectVerification::default();

    verification.durations.model = Self::time(|| Self::compare_model(compiled, reference, &mut verification.model));
    verification.durations.skeleton =
      Self::time(|| Self::compare_skeleton(compiled, reference, &mut verification.skeleton));
    verification.durations.motions =
      Self::time(|| Self::compare_motions(compiled, reference, &mut verification.motions));
    verification.durations.geometry = Self::time(|| {
      verification.stats = Self::compare_geometry(compiled, reference, &mut verification.geometry);
    });

    verification
  }

  /// Compares the faces drawn at rest by two models of one thing, each placed in the world by its own frame.
  ///
  /// The parts cut out of one level's glass by two builds are such models. Each face is held to one of the same texture
  /// and shader whose corners, in winding order, stand within a millimetre with normals within half a degree and
  /// texture coordinates alike. Bones are ignored, and the list is empty where both draw alike.
  pub fn compare_placed(
    compiled: &OgfFile,
    frame: &Affine3d,
    reference: &OgfFile,
    reference_frame: &Affine3d,
  ) -> Vec<String> {
    let materials: Vec<OgfMaterialGeometry<'_>> = OgfMaterialGeometry::collect(compiled);
    let reference_materials: Vec<OgfMaterialGeometry<'_>> = OgfMaterialGeometry::collect(reference);
    let mut differences: Vec<String> = Vec::new();

    for material in &materials {
      let Some(other) = reference_materials
        .iter()
        .find(|other| other.texture == material.texture && other.shader == material.shader)
      else {
        differences.push(format!(
          "{} / {} is not drawn by the reference",
          material.texture, material.shader
        ));
        continue;
      };
      let mut placed: PlacedFaceGrid = PlacedFaceGrid::new(other.get_placed_faces(reference_frame));
      let extra: usize = material
        .get_placed_faces(frame)
        .iter()
        .filter(|face| !placed.take(face))
        .count();
      let missing: usize = placed.count_left();

      if missing > 0 || extra > 0 {
        differences.push(format!(
          "{} / {}: {missing} reference faces not drawn where they stand, {extra} drawn where the reference draws none",
          material.texture, material.shader
        ));
      }
    }

    for other in reference_materials.iter().filter(|other| {
      !materials
        .iter()
        .any(|it| it.texture == other.texture && it.shader == other.shader)
    }) {
      differences.push(format!(
        "the reference's {} / {} is not compiled",
        other.texture, other.shader
      ));
    }

    differences
  }

  /// Measures the time taken by `area`.
  fn time(area: impl FnOnce()) -> Duration {
    let started: Instant = Instant::now();

    area();

    started.elapsed()
  }

  fn compare_model(compiled: &OgfFile, reference: &OgfFile, differences: &mut Vec<String>) {
    let model_type = |file: &OgfFile| match OgfModelType::from_raw(file.header.model_type) {
      // One static visual, drawn from detail levels or whole.
      Some(OgfModelType::Progressive) => String::from(OgfModelType::Normal.name()),
      Some(it) => String::from(it.name()),
      None => OgfModelType::label(file.header.model_type),
    };

    Self::note(differences, "model type", model_type(compiled), model_type(reference));
    // The engine reads the user data as ini text, so a missing terminator is no difference.
    Self::note(
      differences,
      "user data",
      compiled
        .user_data
        .as_ref()
        .map(|it| it.user_data.trim_end_matches('\0')),
      reference
        .user_data
        .as_ref()
        .map(|it| it.user_data.trim_end_matches('\0')),
    );
    // The engine reads only the first line of the LODs, and exporters end it differently.
    Self::note(
      differences,
      "LODs",
      compiled.lods.as_ref().map(|it| it.get_visual_name()),
      reference.lods.as_ref().map(|it| it.get_visual_name()),
    );
    Self::note(
      differences,
      "motion references",
      compiled.kinematics.as_ref().map(|it| &it.motion_refs),
      reference.kinematics.as_ref().map(|it| &it.motion_refs),
    );
  }

  fn compare_skeleton(compiled: &OgfFile, reference: &OgfFile, differences: &mut Vec<String>) {
    let (names, reference_names) = (Self::bones(compiled), Self::bones(reference));

    if names.len() != reference_names.len() {
      differences.push(format!(
        "bones: {} compiled, {} in the reference",
        names.len(),
        reference_names.len()
      ));
    }

    for (index, (bone, other)) in names.iter().zip(&reference_names).enumerate() {
      if bone != other {
        differences.push(format!(
          "bone {index}: {} under '{}', the reference's {} under '{}'",
          bone.0, bone.1, other.0, other.1
        ));
      }
    }

    for ((bone, ik), other) in names.iter().zip(Self::physics(compiled)).zip(Self::physics(reference)) {
      let fields: [(&str, bool); 7] = [
        ("game material", ik.game_material == other.game_material),
        ("shape", ik.shape == other.shape),
        ("joint", Self::is_same_joint(&ik.joint, &other.joint)),
        ("mass", Self::is_same(ik.mass, other.mass)),
        (
          "centre of mass",
          Self::is_same_vector(&ik.center_of_mass, &other.center_of_mass),
        ),
        (
          "bind rotation",
          Self::is_same_vector(&ik.bind_rotation, &other.bind_rotation),
        ),
        (
          "bind position",
          Self::is_same_vector(&ik.bind_position, &other.bind_position),
        ),
      ];
      let differing: Vec<&str> = fields
        .iter()
        .filter(|(_, is_same)| !is_same)
        .map(|(field, _)| *field)
        .collect();

      if !differing.is_empty() {
        differences.push(format!("bone {}: {} differ", bone.0, differing.join(", ")));
      }
    }
  }

  /// Returns whether two stored values are equal, or both not a number.
  ///
  /// Some vanilla bones store a NaN friction, which a round trip keeps.
  fn is_same(first: f32, second: f32) -> bool {
    first == second || (first.is_nan() && second.is_nan())
  }

  fn is_same_vector(first: &Vector3d, second: &Vector3d) -> bool {
    first
      .to_array()
      .iter()
      .zip(second.to_array())
      .all(|(a, b)| Self::is_same(*a, b))
  }

  fn is_same_joint(first: &OgfJointIkData, second: &OgfJointIkData) -> bool {
    let factors = |joint: &OgfJointIkData| {
      [
        joint.spring_factor,
        joint.damping_factor,
        joint.break_force,
        joint.break_torque,
      ]
    };
    let limits = |joint: &OgfJointIkData| {
      joint
        .limits
        .each_ref()
        .map(|limit| [limit.min, limit.max, limit.spring_factor, limit.damping_factor])
    };

    first.kind == second.kind
      && first.ik_flags == second.ik_flags
      && factors(first)
        .iter()
        .zip(factors(second))
        .all(|(a, b)| Self::is_same(*a, b))
      && limits(first)
        .as_flattened()
        .iter()
        .zip(limits(second).as_flattened())
        .all(|(a, b)| Self::is_same(*a, *b))
      && match (first.friction, second.friction) {
        (Some(a), Some(b)) => Self::is_same(a, b),
        (a, b) => a.is_none() && b.is_none(),
      }
  }

  /// Returns the name and parent name of each bone, in stored order.
  fn bones(file: &OgfFile) -> Vec<(&str, &str)> {
    file
      .bones
      .iter()
      .flat_map(|chunk| &chunk.bones)
      .map(|bone| (bone.name.as_str(), bone.parent.as_str()))
      .collect()
  }

  /// Returns the physics of each bone, in bone order.
  fn physics(file: &OgfFile) -> &[OgfBoneIkData] {
    file.ik_data.as_ref().map_or(&[], |it| it.bones.as_slice())
  }

  /// Returns the keys of each own motion, in stored order.
  fn motions(file: &OgfFile) -> Vec<&SkeletonMotionPayload> {
    file
      .motions
      .iter()
      .flat_map(|bank| &bank.motions)
      .map(|motion| &motion.payload)
      .collect()
  }

  /// Returns the motion definitions of a bank, in stored order.
  fn definitions(bank: &SkeletonMotionBank) -> Vec<&SkeletonMotionDefinition> {
    bank.motions.iter().map(|motion| &motion.definition).collect()
  }

  fn compare_motions(compiled: &OgfFile, reference: &OgfFile, differences: &mut Vec<String>) {
    let (own, reference_own) = (Self::motions(compiled), Self::motions(reference));

    if own.len() != reference_own.len() {
      differences.push(format!(
        "own motions: {} compiled, {} in the reference",
        own.len(),
        reference_own.len()
      ));
    }

    for (motion, other) in own.iter().zip(&reference_own) {
      if motion.label != other.label || motion.count != other.count {
        differences.push(format!(
          "motion {} of {} frames, the reference's {} of {}",
          motion.label, motion.count, other.label, other.count
        ));
      } else {
        match MotionDrift::between(motion, other, Self::bones(reference).len()) {
          Ok(drift) if drift.is_none() => {}
          Ok(drift) => differences.push(format!(
            "motion {}: a bone turned {:.3} degrees and moved {:.2} mm from the reference's keys",
            motion.label,
            drift.rotation,
            drift.translation * 1000.0
          )),
          Err(error) => differences.push(format!("motion {}: {error}", motion.label)),
        }
      }
    }

    Self::note(
      differences,
      "motion parts",
      compiled.motions.as_ref().map(|it| &it.parts),
      reference.motions.as_ref().map(|it| &it.parts),
    );
    Self::note(
      differences,
      "motion definitions",
      compiled.motions.as_ref().map(Self::definitions),
      reference.motions.as_ref().map(Self::definitions),
    );
  }

  fn compare_geometry(compiled: &OgfFile, reference: &OgfFile, differences: &mut Vec<String>) -> ObjectGeometryStats {
    let is_near = |first: &Vector3d, second: &Vector3d| {
      first
        .to_array()
        .iter()
        .zip(second.to_array())
        .all(|(a, b)| (a - b).abs() <= Self::BOUNDS_TOLERANCE)
    };
    let (bounds, reference_bounds) = (&compiled.header.bounding_box, &reference.header.bounding_box);

    if !is_near(&bounds.min, &reference_bounds.min) || !is_near(&bounds.max, &reference_bounds.max) {
      differences.push(format!("bounds {bounds:?}, the reference's {reference_bounds:?}"));
    }

    // The export orders children by memory address, which nothing records, and the spread of a surface over children is
    // the exporter's choice. Each texture and shader is therefore compared whole.
    let materials: Vec<OgfMaterialGeometry<'_>> = OgfMaterialGeometry::collect(compiled);
    let reference_materials: Vec<OgfMaterialGeometry<'_>> = OgfMaterialGeometry::collect(reference);
    let mut stats: ObjectGeometryStats = ObjectGeometryStats {
      children: materials.iter().map(|it| it.children).sum(),
      reference_children: reference_materials.iter().map(|it| it.children).sum(),
      progressive_children: materials.iter().map(|it| it.progressive_children).sum(),
      reference_progressive_children: reference_materials.iter().map(|it| it.progressive_children).sum(),
      ..ObjectGeometryStats::default()
    };

    for material in &materials {
      stats.vertices += material.vertices.len();
      stats.faces += material.count_faces();

      match reference_materials
        .iter()
        .find(|other| other.texture == material.texture && other.shader == material.shader)
      {
        Some(other) => Self::compare_material(material, other, &mut stats, differences),
        None => differences.push(format!(
          "{} / {} is not drawn by the reference",
          material.texture, material.shader
        )),
      }
    }

    for other in reference_materials.iter().filter(|other| {
      !materials
        .iter()
        .any(|it| it.texture == other.texture && it.shader == other.shader)
    }) {
      stats.reference_faces += other.count_faces();
      differences.push(format!(
        "the reference's {} / {} is not compiled",
        other.texture, other.shader
      ));
    }

    stats
  }

  fn compare_material(
    material: &OgfMaterialGeometry<'_>,
    other: &OgfMaterialGeometry<'_>,
    stats: &mut ObjectGeometryStats,
    differences: &mut Vec<String>,
  ) {
    let comparison: OgfMaterialComparison = material.compare(other);

    stats.vertices_matched += comparison.vertices_matched;
    stats.vertices_normal_only += comparison.vertices_normal_only;
    stats.reference_faces += other.count_faces();
    stats.faces_matched += comparison.faces_matched;
    stats.reference_flat_faces += comparison.reference_flat_faces;

    if comparison.vertices_matched != material.vertices.len() {
      differences.push(format!(
        "{} / {}: {} of {} vertices have no reference vertex like them, {} of them differing in their normal alone",
        material.texture,
        material.shader,
        material.vertices.len() - comparison.vertices_matched,
        material.vertices.len(),
        comparison.vertices_normal_only
      ));
    }

    if comparison.faces_missing > 0 || comparison.faces_extra > 0 {
      differences.push(format!(
        "{} / {}: {} reference faces not drawn, {} drawn the reference does not",
        material.texture, material.shader, comparison.faces_missing, comparison.faces_extra
      ));
    }

    if comparison.faces_altered > 0 {
      differences.push(format!(
        "{} / {}: {} reference faces drawn with other normals, texture coordinates or weights",
        material.texture, material.shader, comparison.faces_altered
      ));
    }
  }

  /// Notes `label` as differing where `compiled` and `reference` are not equal.
  fn note<T: PartialEq + Debug>(differences: &mut Vec<String>, label: &str, compiled: T, reference: T) {
    if compiled != reference {
      differences.push(format!("{label}: {compiled:?}, the reference's {reference:?}"));
    }
  }
}
