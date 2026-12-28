use xray_ogf::{OgfFile, OgfGeometry, OgfModelType, OgfSlideWindow, OgfVertex, OgfVertexData, OgfVertexLinks};
use xray_skeleton::SkeletonMotionBank;
use xrf_math::{Aabb, Sphere, Vector3d};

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
use crate::pack::visual::flat_skin::FlatSkin;
use crate::pack::visual::visual_mesh::VisualMesh;
use crate::pack::visual::visual_package::VisualPackage;
use crate::pack::visual::visual_skeleton::VisualSkeleton;
use crate::pack::visual::visual_skip::VisualSkip;
use crate::pack::visual::visual_tangent_basis::VisualTangentBasis;
use crate::pack::visual_conversion::{convert_declared_bounds, convert_uvs, convert_vector, reverse_triangle_winding};

/// Packs a parsed OGF visual into buffers for a renderer.
pub struct VisualPacker {}

impl VisualPacker {
  /// Model type of a mesh built in code: `MT_NORMAL`.
  const BUILT_MODEL_TYPE: u8 = 0;

  /// OGF version of a visual built in code, the same as every visual the engine loads.
  const BUILT_VERSION: u8 = 4;

  /// Packs an OGF visual into a description and one buffer; a submesh that cannot be packed is recorded as skipped.
  pub fn pack(file: &OgfFile) -> VisualPackage {
    let mut builder: VisualBufferBuilder = VisualBufferBuilder::new();

    // Skinning links name bones of the whole visual, not of the child that holds them.
    let bone_count: usize = file.bones.as_ref().map_or(0, |it| it.bones.len());

    let submeshes: Vec<VisualSubmesh> = Self::submesh_sources(file)
      .into_iter()
      .enumerate()
      .map(|(index, source)| Self::pack_submesh(&mut builder, index as u32, source, bone_count))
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

  /// Packs meshes built in code, one submesh each, in the same form as an OGF visual.
  pub fn pack_meshes(meshes: &[VisualMesh]) -> VisualPackage {
    let mut builder: VisualBufferBuilder = VisualBufferBuilder::new();
    let submeshes: Vec<VisualSubmesh> = meshes
      .iter()
      .enumerate()
      .map(|(index, mesh)| VisualSubmesh {
        index: index as u32,
        model_type: Self::BUILT_MODEL_TYPE,
        model_type_label: OgfModelType::label(Self::BUILT_MODEL_TYPE),
        texture_name: mesh.texture_name.clone(),
        shader_name: mesh.shader_name.clone(),
        content: Self::pack_mesh(&mut builder, mesh)
          .map_or_else(VisualSubmeshContent::from, VisualSubmeshContent::from),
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
        // A built mesh declares no bounds of its own.
        declared_bounds: computed_bounds.clone().unwrap_or(VisualBounds {
          bounding_box: Aabb::of_point(&Vector3d::ZERO),
          bounding_sphere: Sphere {
            center: Vector3d::ZERO,
            radius: 0.0,
          },
        }),
        computed_bounds,
        submeshes,
        bones: Vec::new(),
        motion_refs: Vec::new(),
        embedded_motions: Vec::new(),
        buffer_length: builder.length(),
      },
      buffer: builder.into_buffer(),
    }
  }

  /// Packs one built mesh, deriving its tangents and binormals from its uvs.
  fn pack_mesh(builder: &mut VisualBufferBuilder, mesh: &VisualMesh) -> Result<VisualGeometry, VisualSkip> {
    let count: usize = mesh.positions.len();

    if count == 0 || mesh.indices.is_empty() || !mesh.indices.len().is_multiple_of(3) {
      return Err(VisualSkip::malformed("A built mesh has no whole triangles"));
    }

    if mesh.normals.len() != count || mesh.uvs.len() != count || mesh.indices.iter().any(|it| usize::from(*it) >= count)
    {
      return Err(VisualSkip::malformed(
        "A built mesh's attributes disagree on its vertices",
      ));
    }

    let positions: Vec<Vector3d> = mesh
      .positions
      .iter()
      .map(|[x, y, z]| Vector3d { x: *x, y: *y, z: *z })
      .collect();
    let bounds: VisualBounds = VisualBounds::from_indexed_positions(&positions, &mesh.indices)
      .ok_or_else(|| VisualSkip::malformed("A built mesh reaches no vertex"))?;
    let (tangents, binormals) = VisualTangentBasis::of(mesh);
    let level: VisualDrawRange = VisualDrawRange {
      start: 0,
      count: mesh.indices.len() as u32,
    };

    Ok(VisualGeometry {
      vertex_count: count as u32,
      index_count: mesh.indices.len() as u32,
      positions: builder.push_f32_section(mesh.positions.as_flattened()),
      normals: builder.push_f32_section(mesh.normals.as_flattened()),
      tangents: builder.push_f32_section(tangents.as_flattened()),
      binormals: builder.push_f32_section(binormals.as_flattened()),
      uvs: builder.push_f32_section(mesh.uvs.as_flattened()),
      indices: builder.push_u16_section(&mesh.indices),
      skin: None,
      detail_levels: vec![level],
      bounds,
    })
  }

  /// Returns whether any part of `file` holds skinned vertices, the only ones [`Self::pack`] packs.
  ///
  /// A visual with static vertices alone, such as a level's or a rigid object's, packs to no geometry.
  pub fn holds_skinned_vertices(file: &OgfFile) -> bool {
    Self::submesh_sources(file).into_iter().any(|source| {
      matches!(
        source.geometry.as_ref().and_then(|geometry| geometry.vertices.as_ref()),
        Some(OgfVertexData::Skinned(_))
      )
    })
  }

  /// Returns the drawable parts of a visual, in file order.
  fn submesh_sources(file: &OgfFile) -> Vec<&OgfFile> {
    match file.children.as_ref().map(|it| it.nested.as_slice()) {
      Some(nested) if !nested.is_empty() => nested.iter().collect(),
      _ => vec![file],
    }
  }

  fn pack_submesh(builder: &mut VisualBufferBuilder, index: u32, source: &OgfFile, bone_count: usize) -> VisualSubmesh {
    let model_type: u8 = source.header.model_type;

    VisualSubmesh {
      index,
      model_type,
      model_type_label: OgfModelType::label(model_type),
      texture_name: source.texture.as_ref().map(|it| it.texture_name.clone()),
      shader_name: source.texture.as_ref().map(|it| it.shader_name.clone()),
      content: Self::pack_geometry(builder, source, bone_count)
        .map_or_else(VisualSubmeshContent::from, VisualSubmeshContent::from),
    }
  }

  /// Returns the merged extent of the packed submeshes, or `None` when none has geometry.
  fn compute_bounds(submeshes: &[VisualSubmesh]) -> Option<VisualBounds> {
    submeshes
      .iter()
      .filter_map(|submesh| submesh.geometry())
      .map(|geometry| geometry.bounds.clone())
      .reduce(VisualBounds::merge)
  }

  /// Converts and appends the attributes of one submesh, or returns the reason it has none.
  fn pack_geometry(
    builder: &mut VisualBufferBuilder,
    source: &OgfFile,
    bone_count: usize,
  ) -> Result<VisualGeometry, VisualSkip> {
    // Geometry can live in a shared container outside the file, so a missing chunk is unsupported rather than
    // malformed.
    let geometry: &OgfGeometry = source
      .geometry
      .as_ref()
      .ok_or_else(|| VisualSkip::unsupported("Carries no geometry chunk"))?;

    let vertices: &[OgfVertex] = match (&geometry.vertices, geometry.vertex_format) {
      (Some(OgfVertexData::Skinned(vertices)), _) => vertices,
      (Some(OgfVertexData::Static(_)), Some(format)) => {
        return Err(VisualSkip::unsupported(format!(
          "Static vertex format {format:#010x} is not packed, only skinned meshes are"
        )));
      }
      (_, Some(format)) => {
        return Err(VisualSkip::unsupported(format!(
          "Vertex format {format:#010x} has no known layout"
        )));
      }
      (_, None) => return Err(VisualSkip::unsupported("Carries no vertex chunk")),
    };

    if vertices.is_empty() {
      return Err(VisualSkip::malformed("Vertex chunk is empty"));
    }

    let indices: &Vec<u16> = geometry
      .indices
      .as_ref()
      .ok_or_else(|| VisualSkip::unsupported("Carries no index chunk"))?;

    if indices.is_empty() {
      return Err(VisualSkip::malformed("Index chunk is empty"));
    }

    if !indices.len().is_multiple_of(3) {
      return Err(VisualSkip::malformed(format!(
        "Index count {} is not a whole number of triangles",
        indices.len()
      )));
    }

    let detail_levels: Vec<VisualDrawRange> =
      Self::resolve_detail_levels(source, indices, vertices.len(), source.header.model_type)?;
    let draw_range: VisualDrawRange = detail_levels[0];

    let positions: Vec<Vector3d> = vertices.iter().map(|it| convert_vector(&it.position)).collect();
    let drawn_start: usize = draw_range.start as usize;
    let bounds: VisualBounds = VisualBounds::from_indexed_positions(
      &positions,
      &indices[drawn_start..drawn_start + draw_range.count as usize],
    )
    .ok_or_else(|| VisualSkip::malformed("Drawn range reaches no vertex"))?;

    let flat_positions: Vec<f32> = positions.iter().flat_map(|it| [it.x, it.y, it.z]).collect();
    let flat_normals: Vec<f32> = Self::flatten_directions(vertices, |it| &it.normal);
    let flat_tangents: Vec<f32> = Self::flatten_directions(vertices, |it| &it.tangent);
    let flat_binormals: Vec<f32> = Self::flatten_directions(vertices, |it| &it.binormal);
    let flat_uvs: Vec<f32> = vertices
      .iter()
      .flat_map(|it| {
        let (u, v) = convert_uvs(it.texture_u, it.texture_v);

        [u, v]
      })
      .collect();

    let skin: Option<FlatSkin> = Self::flatten_skin(vertices, bone_count)?;

    let mut wound_indices: Vec<u16> = indices.clone();

    reverse_triangle_winding(&mut wound_indices);

    Ok(VisualGeometry {
      vertex_count: vertices.len() as u32,
      index_count: wound_indices.len() as u32,
      positions: builder.push_f32_section(&flat_positions),
      normals: builder.push_f32_section(&flat_normals),
      tangents: builder.push_f32_section(&flat_tangents),
      binormals: builder.push_f32_section(&flat_binormals),
      uvs: builder.push_f32_section(&flat_uvs),
      indices: builder.push_u16_section(&wound_indices),
      skin: skin.map(|it| VisualSkin {
        indices: builder.push_u16_section(&it.indices),
        weights: builder.push_f32_section(&it.weights),
      }),
      detail_levels,
      bounds,
    })
  }

  /// Returns one direction of every vertex in renderer space, three floats each.
  fn flatten_directions(vertices: &[OgfVertex], direction: impl Fn(&OgfVertex) -> &Vector3d) -> Vec<f32> {
    vertices
      .iter()
      .flat_map(|it| {
        let converted: Vector3d = convert_vector(direction(it));

        [converted.x, converted.y, converted.z]
      })
      .collect()
  }

  /// Returns the skinning links of every vertex, padded to four, or `None` when the geometry has none.
  ///
  /// # Errors
  ///
  /// Returns a malformed skip when a link names a bone the visual does not have; the engine would index out of bounds.
  fn flatten_skin(vertices: &[OgfVertex], bone_count: usize) -> Result<Option<FlatSkin>, VisualSkip> {
    if bone_count == 0 || vertices.iter().all(|it| it.links.is_empty()) {
      return Ok(None);
    }

    const { assert!(OgfVertexLinks::CAPACITY <= VisualSkin::LINKS) };

    let mut indices: Vec<u16> = Vec::with_capacity(vertices.len() * VisualSkin::LINKS);
    let mut weights: Vec<f32> = Vec::with_capacity(vertices.len() * VisualSkin::LINKS);

    for vertex in vertices {
      for link in &vertex.links {
        if link.bone as usize >= bone_count {
          return Err(VisualSkip::malformed(format!(
            "A vertex is skinned to bone {}, and the skeleton has {bone_count}",
            link.bone
          )));
        }

        indices.push(link.bone);
        weights.push(link.weight);
      }

      for _ in vertex.links.len()..VisualSkin::LINKS {
        indices.push(0);
        weights.push(0.0);
      }
    }

    Ok(Some(FlatSkin { indices, weights }))
  }

  /// Returns the index ranges a submesh can be drawn at, finest first: all indices, or the usable windows of a
  /// progressive mesh.
  fn resolve_detail_levels(
    source: &OgfFile,
    indices: &[u16],
    vertex_count: usize,
    model_type: u8,
  ) -> Result<Vec<VisualDrawRange>, VisualSkip> {
    let is_progressive: bool = OgfModelType::from_raw(model_type).is_some_and(OgfModelType::is_progressive);
    let run: VisualIndexRun<'_> = VisualIndexRun::new(indices, u32::try_from(vertex_count).unwrap_or(u32::MAX));

    if !is_progressive {
      let whole: VisualDrawRange = VisualDrawRange {
        start: 0,
        count: indices.len() as u32,
      };

      Self::check_level(&run, whole).map_err(|reason| VisualSkip::malformed(format!("Drawn range {reason}")))?;

      return Ok(vec![whole]);
    }

    // Drawing the whole buffer instead would draw every detail level at once.
    let windows: &[OgfSlideWindow] = source
      .swi_data
      .as_ref()
      .map(|swi| swi.windows.as_slice())
      .filter(|windows| !windows.is_empty())
      .ok_or_else(|| {
        VisualSkip::malformed("Progressive geometry carries no detail table, so its full detail range is unknown")
      })?;

    let mut levels: Vec<VisualDrawRange> = Vec::with_capacity(windows.len());

    for (level, window) in windows.iter().enumerate() {
      let range: VisualDrawRange = VisualDrawRange {
        start: window.offset,
        count: u32::from(window.num_tris) * 3,
      };

      match Self::check_level(&run, range) {
        Ok(()) => levels.push(range),
        // A submesh is unusable without its finest level, while a bad coarser level is only dropped.
        Err(reason) => {
          if level == 0 {
            return Err(VisualSkip::malformed(format!("Detail level 0 {reason}")));
          }

          log::warn!("Dropping unusable detail level {level}, which {reason}");
        }
      }
    }

    Ok(levels)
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
