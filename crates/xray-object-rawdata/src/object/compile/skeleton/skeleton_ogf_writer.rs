use xray_chunk::ChunkWriter;
use xray_editable_object::{EditableBone, EditableObjectFile};
use xray_ogf::{
  OgfBone, OgfBoneIkData, OgfBonesChunk, OgfChildrenChunk, OgfDescriptionChunk, OgfGeometry, OgfHeaderChunk,
  OgfIkDataChunk, OgfJointIkData, OgfKinematicsChunk, OgfLodsChunk, OgfModelType, OgfSwiDataChunk, OgfTextureChunk,
  OgfUserDataChunk, OgfVertex, OgfVertexLink, OgfVertexLinks,
};
use xray_skeleton::SkeletonMotionBank;
use xrf_error::XrfResult;
use xrf_geometry::{MeshVertex, MeshVertexBone};
use xrf_math::{Aabb, Vector3d};

use crate::object::compile::geometry::child_levels::ChildLevels;
use crate::object::compile::motion::motion_export::MotionExport;
use crate::object::compile::object_compile_source::ObjectCompileSource;
use crate::object::compile::ogf_export_chunks::OgfExportChunks;
use crate::object::compile::packing_method::PackingMethod;
use crate::object::compile::skeleton::skeleton_geometry::SkeletonGeometry;
use crate::object::compile::skeleton::skeleton_split::SkeletonSplit;
use crate::object::joint_limit_sense::JointLimitSense;

/// Writes a skeleton object's OGF as `CExportSkeleton::ExportGeometry` and `ExportMotions` do.
///
/// The chunks are the header, the description, a child per split, the bone names and boxes, their physics, the class
/// script and the LODs. The object's own motions with their parameters follow, or the motion files it references.
pub(crate) struct SkeletonOgfWriter;

impl SkeletonOgfWriter {
  /// `OGF_IKDATA_VERSION`, a record that carries joint friction.
  const IK_DATA_VERSION: u32 = 1;

  /// Mass of a bone that stores none (`CBone::ResetData`).
  const DEFAULT_MASS: f32 = 10.0;

  /// Writes the OGF, the keys of its own motions stored as `packing` has them.
  ///
  /// # Errors
  ///
  /// Returns an error where the object's own motions do not export (see [`MotionExport::of`]), or a chunk does not
  /// write, such as a description time past the 32-bit times it was authored with.
  pub(crate) fn write(
    object: &EditableObjectFile,
    geometry: &SkeletonGeometry,
    source: &ObjectCompileSource,
    packing: PackingMethod,
  ) -> XrfResult<Vec<u8>> {
    let bones: &[EditableBone] = object.bones.as_deref().unwrap_or_default();
    let motion_references: &[String] = object.motion_references.as_deref().unwrap_or_default();
    let motions: Option<SkeletonMotionBank> = MotionExport::of(object, packing)?;
    let mut file: ChunkWriter = ChunkWriter::new();

    OgfExportChunks::write_chunk(
      &mut file,
      OgfHeaderChunk::CHUNK_ID,
      &OgfExportChunks::header(
        if motion_references.is_empty() && motions.is_none() {
          OgfModelType::SkeletonRigid
        } else {
          OgfModelType::SkeletonAnim
        },
        &Self::get_bounds(geometry.splits.iter().flat_map(|split| &split.levels.mesh.vertices)),
      ),
    )?;
    OgfExportChunks::write_chunk(
      &mut file,
      OgfDescriptionChunk::CHUNK_ID,
      &OgfExportChunks::description(object, source),
    )?;

    let children: Vec<Vec<u8>> = geometry
      .splits
      .iter()
      .map(Self::write_child)
      .collect::<XrfResult<_>>()?;

    OgfChildrenChunk::write_nested(&mut file, &children)?;

    OgfExportChunks::write_chunk(
      &mut file,
      OgfBonesChunk::CHUNK_ID,
      &OgfBonesChunk {
        bones: bones
          .iter()
          .zip(geometry.get_bone_boxes(bones))
          .map(|(bone, obb)| OgfBone {
            name: bone.definition.name.clone(),
            parent: bone.definition.parent.clone(),
            obb,
          })
          .collect(),
      },
    )?;

    let mut ik_data: ChunkWriter = ChunkWriter::new();

    OgfIkDataChunk {
      bones: bones.iter().map(Self::ik_data).collect(),
    }
    .write(&mut ik_data)?;
    ik_data.flush_chunk_into(&mut file, OgfIkDataChunk::CHUNK_ID)?;

    // The class script is written terminated (`w_stringZ`), the LODs as a line (`w_string`).
    if let Some(script) = object.class_script.as_deref().filter(|script| !script.is_empty()) {
      OgfExportChunks::write_chunk(
        &mut file,
        OgfUserDataChunk::CHUNK_ID,
        &OgfUserDataChunk {
          user_data: format!("{script}\0"),
        },
      )?;
    }

    if let Some(lods) = object.lods.as_deref().filter(|lods| !lods.is_empty()) {
      OgfExportChunks::write_chunk(
        &mut file,
        OgfLodsChunk::CHUNK_ID,
        &OgfLodsChunk {
          lods: format!("{lods}\r\n"),
        },
      )?;
    }

    // An object referencing motion files plays those and writes none of its own (`ExportMotionKeys`).
    if let Some(motions) = &motions {
      motions.write_to(&mut file)?;
    } else if !motion_references.is_empty() {
      let mut kinematics: ChunkWriter = ChunkWriter::new();

      OgfKinematicsChunk {
        source_chunk_id: OgfKinematicsChunk::CHUNK_ID,
        motion_refs: motion_references.to_vec(),
        trailing: Vec::new(),
      }
      .write(&mut kinematics)?;
      kinematics.flush_chunk_into(&mut file, OgfKinematicsChunk::CHUNK_ID)?;
    }

    Ok(file.into_bytes())
  }

  /// Writes the skinned child of a split: header, texture, vertices, indices and level windows
  /// (`CExportSkeleton::SSplit::Save`).
  fn write_child(split: &SkeletonSplit) -> XrfResult<Vec<u8>> {
    let mut child: ChunkWriter = ChunkWriter::new();
    let windows: Option<OgfSwiDataChunk> = ChildLevels::get_windows_chunk(&split.levels);
    let model_type: OgfModelType = match windows {
      Some(_) => OgfModelType::SkeletonGeomdefPm,
      None => OgfModelType::SkeletonGeomdefSt,
    };

    OgfExportChunks::write_chunk(
      &mut child,
      OgfHeaderChunk::CHUNK_ID,
      &OgfExportChunks::header(model_type, &Self::get_bounds(&split.levels.mesh.vertices)),
    )?;
    OgfExportChunks::write_chunk(
      &mut child,
      OgfTextureChunk::CHUNK_ID,
      &OgfTextureChunk {
        texture_name: split.texture.clone(),
        shader_name: split.shader.clone(),
        trailing: Vec::new(),
      },
    )?;

    let vertices: Vec<OgfVertex> = split
      .levels
      .mesh
      .vertices
      .iter()
      .map(|vertex| Self::pack_ogf_vertex(vertex, split.link_count))
      .collect();

    OgfGeometry::write_skinned(&mut child, &vertices, &split.levels.list_indices())?;

    if let Some(windows) = &windows {
      OgfExportChunks::write_chunk(&mut child, OgfSwiDataChunk::CHUNK_ID, windows)?;
    }

    Ok(child.into_bytes())
  }

  /// Lays out a vertex in the `link_count` of its split, as `Save` does.
  ///
  /// Bones go strongest first, a two-link vertex stores the second bone's share, and padding repeats the first bone
  /// weightless.
  fn pack_ogf_vertex(vertex: &MeshVertex, link_count: u8) -> OgfVertex {
    let mut bones: Vec<MeshVertexBone> = vertex.bones.clone();

    // The sort is stable, as the export's `sort_by_weight` is over a handful of bones.
    bones.sort_by(|first, second| second.weight.total_cmp(&first.weight));

    let first: MeshVertexBone = bones[0];
    let link = |bone: u16, weight: f32| OgfVertexLink { bone, weight };
    let links: Vec<OgfVertexLink> = match link_count {
      1 => vec![link(first.bone, 1.0)],
      2 => {
        let (second, stored): (u16, f32) = match bones.get(1) {
          Some(second) => (second.bone, second.weight / (first.weight + second.weight)),
          None => (first.bone, 1.0),
        };

        vec![link(first.bone, 1.0 - stored), link(second, stored)]
      }
      count => {
        let count: usize = usize::from(count);
        let mut links: Vec<OgfVertexLink> = (0..count)
          .map(|index| match bones.get(index) {
            Some(bone) => link(bone.bone, bone.weight),
            None => link(first.bone, 0.0),
          })
          .collect();
        let stored: f32 = links[..count - 1].iter().map(|link| link.weight).sum();

        links[count - 1].weight = 1.0 - stored;
        links
      }
    };

    OgfVertex {
      position: vertex.position,
      normal: vertex.normal,
      tangent: vertex.tangent,
      binormal: vertex.binormal,
      texture_u: vertex.texture_coordinate.x,
      texture_v: vertex.texture_coordinate.y,
      links: OgfVertexLinks::from_slice(&links),
    }
  }

  /// Returns the physics record of a bone, its joint limits in the physics engine's sense (`CBone::ExportOGF`).
  fn ik_data(bone: &EditableBone) -> OgfBoneIkData {
    OgfBoneIkData {
      version: Self::IK_DATA_VERSION,
      game_material: bone.game_material.clone(),
      shape: bone.shape.clone(),
      joint: OgfJointIkData {
        kind: bone.joint.kind,
        limits: bone.joint.limits.clone().map(JointLimitSense::flip),
        spring_factor: bone.joint.spring_factor,
        damping_factor: bone.joint.damping_factor,
        ik_flags: bone.joint_flags.unwrap_or(0),
        break_force: bone.joint_break.as_ref().map_or(0.0, |it| it.force),
        break_torque: bone.joint_break.as_ref().map_or(0.0, |it| it.torque),
        friction: Some(bone.friction.unwrap_or(0.0)),
      },
      bind_rotation: bone.bind_pose.rotation,
      bind_position: bone.bind_pose.offset,
      mass: bone.mass.as_ref().map_or(Self::DEFAULT_MASS, |it| it.mass),
      center_of_mass: bone.mass.as_ref().map_or(Vector3d::ZERO, |it| it.center),
    }
  }

  fn get_bounds<'a>(vertices: impl IntoIterator<Item = &'a MeshVertex>) -> Aabb {
    OgfExportChunks::get_bounds(vertices.into_iter().map(|vertex| &vertex.position))
  }
}
