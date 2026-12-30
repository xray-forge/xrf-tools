use xray_ogf::{OgfFile, OgfModelType, OgfTextureChunk, OgfVertexData};
use xray_skeleton::SkeletonMotionBank;
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_mesh::{Mesh, MeshDetailLevel, MeshSkin, MeshTangents};
use xrf_mesh_xray_import::{XrayMaterialName, XrayMeshError, XrayMeshImport};
use xrf_skeleton::Skeleton;

use crate::data::visual::bounds::visual_bounds::VisualBounds;
use crate::data::visual::geometry::visual_draw_range::VisualDrawRange;
use crate::data::visual::geometry::visual_geometry::VisualGeometry;
use crate::data::visual::geometry::visual_skin::VisualSkin;
use crate::data::visual::geometry::visual_submesh::VisualSubmesh;
use crate::data::visual::geometry::visual_submesh_content::VisualSubmeshContent;
use crate::data::visual::visual_description::VisualDescription;
use crate::pack::buffer::visual_buffer_builder::VisualBufferBuilder;
use crate::pack::buffer::visual_index_run::VisualIndexRun;
use crate::pack::buffer::visual_index_window::VisualIndexWindow;
use crate::pack::visual::visual_package::VisualPackage;
use crate::pack::visual::visual_skeleton::VisualSkeleton;
use crate::pack::visual::visual_skip::VisualSkip;
use crate::pack::visual::visual_tangent_basis::VisualTangentBasis;
use crate::pack::visual_conversion::{convert_declared_bounds, reverse_triangle_winding};

/// Packs the meshes of a model into buffers for a renderer.
pub struct VisualPacker {}

impl VisualPacker {
  /// Model type of a mesh that comes from no OGF: `MT_NORMAL`.
  const BUILT_MODEL_TYPE: u8 = 0;

  /// OGF version of a visual that comes from no OGF, the same as every visual the engine loads.
  const BUILT_VERSION: u8 = 4;

  /// Packs the skinned parts of an OGF visual into a description and one buffer; a part that cannot be packed is
  /// recorded as skipped.
  pub fn pack(file: &OgfFile) -> VisualPackage {
    // Skinning links name bones of the whole visual, not of the child that holds them.
    let bone_count: usize = file.bones.as_ref().map_or(0, |it| it.bones.len());

    Self::pack_parts(file, |part| XrayMeshImport::read_skinned(part, bone_count))
  }

  /// Packs the static parts of an OGF visual as [`Self::pack`] does the skinned ones, with tangents derived from their
  /// uvs.
  pub fn pack_static(file: &OgfFile) -> VisualPackage {
    Self::pack_parts(file, XrayMeshImport::read_static)
  }

  /// Packs what `read` gives for each part of an OGF visual, under the description the file declares.
  fn pack_parts(file: &OgfFile, read: impl Fn(&OgfFile) -> Result<Mesh, XrayMeshError>) -> VisualPackage {
    let mut builder: VisualBufferBuilder = VisualBufferBuilder::new();

    let submeshes: Vec<VisualSubmesh> = XrayMeshImport::list_parts(file)
      .into_iter()
      .enumerate()
      .map(|(index, part)| {
        let model_type: u8 = part.header.model_type;
        let texture: Option<&OgfTextureChunk> = part.texture.as_ref();

        VisualSubmesh {
          index: index as u32,
          model_type,
          model_type_label: OgfModelType::label(model_type),
          texture_name: texture.map(|it| it.texture_name.clone()),
          shader_name: texture.map(|it| it.shader_name.clone()),
          content: read(part)
            .map_err(VisualSkip::from)
            .and_then(|mesh| Self::pack_mesh(&mut builder, mesh))
            .map_or_else(VisualSubmeshContent::from, VisualSubmeshContent::from),
        }
      })
      .collect();

    let computed_bounds: Option<VisualBounds> = Self::compute_bounds(&submeshes);

    let description: VisualDescription = VisualDescription {
      version: file.header.version,
      model_type: file.header.model_type,
      model_type_label: OgfModelType::label(file.header.model_type),
      shader_id: file.header.shader_id,
      source_file: file
        .get_description()
        .map(|it| it.source_file.clone())
        .filter(|it| !it.is_empty()),
      declared_bounds: convert_declared_bounds(&file.header.bounding_box, &file.header.bounding_sphere),
      computed_bounds,
      submeshes,
      bones: file
        .bones
        .as_ref()
        .map(|it| VisualSkeleton::convert_bones(&it.bones, file.ik_data.as_ref().map(|ik| ik.bones.as_slice())))
        .unwrap_or_default(),
      motion_refs: file
        .kinematics
        .as_ref()
        .map(|it| it.motion_refs.clone())
        .unwrap_or_default(),
      // The engine finds a motion by its definition's name, not by its payload's label.
      embedded_motions: file
        .motions
        .iter()
        .flat_map(SkeletonMotionBank::list_motion_names)
        .map(String::from)
        .collect(),
      buffer_length: builder.length(),
    };

    VisualPackage {
      description,
      buffer: builder.into_buffer(),
    }
  }

  /// Packs rigid meshes as [`Self::pack_model`] does those of a model.
  pub fn pack_meshes(meshes: Vec<Mesh>) -> VisualPackage {
    Self::pack_model(meshes, &Skeleton::default())
  }

  /// Packs the meshes of a model that comes from no OGF, one submesh each, in the same form as an OGF visual. The bones
  /// of `skeleton` move them.
  ///
  /// The name of a mesh's material is read as an [`XrayMaterialName`].
  pub fn pack_model(meshes: Vec<Mesh>, skeleton: &Skeleton) -> VisualPackage {
    let mut builder: VisualBufferBuilder = VisualBufferBuilder::new();
    let submeshes: Vec<VisualSubmesh> = meshes
      .into_iter()
      .enumerate()
      .map(|(index, mesh)| {
        let material: XrayMaterialName = mesh.material.as_deref().map(XrayMaterialName::from).unwrap_or_default();

        VisualSubmesh {
          index: index as u32,
          model_type: Self::BUILT_MODEL_TYPE,
          model_type_label: OgfModelType::label(Self::BUILT_MODEL_TYPE),
          texture_name: Some(material.texture).filter(|it| !it.is_empty()),
          shader_name: Some(material.shader).filter(|it| !it.is_empty()),
          content: Self::check_bones(&mesh, skeleton.bones.len())
            .and_then(|()| Self::pack_mesh(&mut builder, mesh))
            .map_or_else(VisualSubmeshContent::from, VisualSubmeshContent::from),
        }
      })
      .collect();
    let computed_bounds: Option<VisualBounds> = Self::compute_bounds(&submeshes);

    VisualPackage {
      description: VisualDescription {
        version: Self::BUILT_VERSION,
        model_type: Self::BUILT_MODEL_TYPE,
        model_type_label: OgfModelType::label(Self::BUILT_MODEL_TYPE),
        shader_id: 0,
        source_file: None,
        // A mesh declares no bounds of its own.
        declared_bounds: computed_bounds.clone().unwrap_or(VisualBounds {
          bounding_box: Aabb::of_point(&Vector3d::ZERO),
          bounding_sphere: Sphere {
            center: Vector3d::ZERO,
            radius: 0.0,
          },
        }),
        computed_bounds,
        submeshes,
        bones: VisualSkeleton::convert_skeleton(skeleton),
        motion_refs: Vec::new(),
        embedded_motions: Vec::new(),
        buffer_length: builder.length(),
      },
      buffer: builder.into_buffer(),
    }
  }

  /// Packs one mesh, or returns the reason it cannot be drawn.
  fn pack_mesh(builder: &mut VisualBufferBuilder, mut mesh: Mesh) -> Result<VisualGeometry, VisualSkip> {
    let count: usize = mesh.positions.len();

    Self::check_lists(&mesh)?;
    Self::convert_mesh(&mut mesh);

    let indices: Vec<u16> = mesh.indices.iter().map(|index| *index as u16).collect();
    let detail_levels: Vec<VisualDrawRange> = Self::resolve_detail_levels(&mesh.detail_levels, &indices, count)?;
    let VisualDrawRange { start, count: drawn } = detail_levels[0];
    let bounds: VisualBounds =
      VisualBounds::from_indexed_positions(&mesh.positions, &indices[start as usize..(start + drawn) as usize])
        .ok_or_else(|| VisualSkip::malformed("Drawn range reaches no vertex"))?;
    let MeshTangents { tangents, binormals } = match mesh.tangents.take() {
      Some(authored) => authored,
      None => VisualTangentBasis::of(&mesh),
    };

    Ok(VisualGeometry {
      vertex_count: count as u32,
      index_count: indices.len() as u32,
      positions: builder.push_f32_section(mesh.positions.as_flattened()),
      normals: builder.push_f32_section(mesh.normals.as_flattened()),
      tangents: builder.push_f32_section(tangents.as_flattened()),
      binormals: builder.push_f32_section(binormals.as_flattened()),
      uvs: builder.push_f32_section(mesh.uvs.as_flattened()),
      indices: builder.push_u16_section(&indices),
      skin: mesh.skin.map(|MeshSkin { bones, weights }| VisualSkin {
        indices: builder.push_u16_section(bones.as_flattened()),
        weights: builder.push_f32_section(weights.as_flattened()),
      }),
      detail_levels,
      bounds,
    })
  }

  /// Checks that the bones which move a mesh are among the `count` of its model.
  fn check_bones(mesh: &Mesh, count: usize) -> Result<(), VisualSkip> {
    match mesh
      .skin
      .iter()
      .flat_map(|it| it.bones.as_flattened())
      .find(|it| usize::from(**it) >= count)
    {
      Some(bone) => Err(VisualSkip::malformed(format!(
        "A vertex is skinned to bone {bone}, and the skeleton has {count}"
      ))),
      None => Ok(()),
    }
  }

  /// Checks that a mesh has whole triangles of 16-bit indices, and a value of every attribute it carries for each vertex.
  fn check_lists(mesh: &Mesh) -> Result<(), VisualSkip> {
    let count: usize = mesh.positions.len();

    if count == 0 {
      return Err(VisualSkip::malformed("Holds no vertices"));
    }

    if mesh.indices.is_empty() {
      return Err(VisualSkip::malformed("Holds no indices"));
    }

    if !mesh.indices.len().is_multiple_of(3) {
      return Err(VisualSkip::malformed(format!(
        "Index count {} is not a whole number of triangles",
        mesh.indices.len()
      )));
    }

    if mesh.indices.iter().any(|index| *index > u32::from(u16::MAX)) {
      return Err(VisualSkip::unsupported(format!(
        "Names a vertex past {}, the last a 16-bit index reaches",
        u16::MAX
      )));
    }

    let is_whole: bool = mesh.normals.len() == count
      && mesh.uvs.len() == count
      && mesh
        .tangents
        .as_ref()
        .is_none_or(|it| it.tangents.len() == count && it.binormals.len() == count)
      && mesh
        .skin
        .as_ref()
        .is_none_or(|it| it.bones.len() == count && it.weights.len() == count);

    match is_whole {
      true => Ok(()),
      false => Err(VisualSkip::malformed(
        "Its attributes disagree on the number of vertices",
      )),
    }
  }

  /// Converts a mesh to renderer space in place, as [`convert_vector`](crate::convert_vector) does one vector.
  fn convert_mesh(mesh: &mut Mesh) {
    let directions = mesh
      .tangents
      .iter_mut()
      .flat_map(|it| [&mut it.tangents, &mut it.binormals]);

    for [_, _, z] in [&mut mesh.positions, &mut mesh.normals]
      .into_iter()
      .chain(directions)
      .flatten()
    {
      *z = -*z;
    }

    reverse_triangle_winding(&mut mesh.indices);
  }

  /// Returns whether any part of `file` holds skinned vertices, the only ones [`Self::pack`] packs.
  ///
  /// A visual with static vertices alone, such as a level's or a rigid object's, packs through [`Self::pack_static`].
  pub fn holds_skinned_vertices(file: &OgfFile) -> bool {
    XrayMeshImport::list_parts(file).into_iter().any(|part| {
      matches!(
        part.geometry.as_ref().and_then(|geometry| geometry.vertices.as_ref()),
        Some(OgfVertexData::Skinned(_))
      )
    })
  }

  /// Returns the merged extent of the packed submeshes, or `None` when none has geometry.
  fn compute_bounds(submeshes: &[VisualSubmesh]) -> Option<VisualBounds> {
    submeshes
      .iter()
      .filter_map(|submesh| submesh.geometry())
      .map(|geometry| geometry.bounds.clone())
      .reduce(VisualBounds::merge)
  }

  /// Returns the index ranges a mesh can be drawn at, finest first: all indices, or the usable ones of its levels.
  fn resolve_detail_levels(
    levels: &[MeshDetailLevel],
    indices: &[u16],
    vertex_count: usize,
  ) -> Result<Vec<VisualDrawRange>, VisualSkip> {
    let run: VisualIndexRun<'_> = VisualIndexRun::new(indices, u32::try_from(vertex_count).unwrap_or(u32::MAX));

    if levels.is_empty() {
      let whole: VisualDrawRange = VisualDrawRange {
        start: 0,
        count: indices.len() as u32,
      };

      Self::check_level(&run, whole).map_err(|reason| VisualSkip::malformed(format!("Drawn range {reason}")))?;

      return Ok(vec![whole]);
    }

    let mut usable: Vec<VisualDrawRange> = Vec::with_capacity(levels.len());

    for (level, MeshDetailLevel { start, count }) in levels.iter().copied().enumerate() {
      let range: VisualDrawRange = VisualDrawRange { start, count };

      match Self::check_level(&run, range) {
        Ok(()) => usable.push(range),
        // A mesh is unusable without its finest level, while a bad coarser level is only dropped.
        Err(reason) => {
          if level == 0 {
            return Err(VisualSkip::malformed(format!("Detail level 0 {reason}")));
          }

          log::warn!("Dropping unusable detail level {level}, which {reason}");
        }
      }
    }

    Ok(usable)
  }

  /// Checks that a range lies within the indices and names only existing vertices; the error is the reason.
  fn check_level(run: &VisualIndexRun<'_>, range: VisualDrawRange) -> Result<(), String> {
    run
      .check(VisualIndexWindow {
        count: range.count,
        offset: range.start,
      })
      .map_err(|fault| fault.to_string())
  }
}
