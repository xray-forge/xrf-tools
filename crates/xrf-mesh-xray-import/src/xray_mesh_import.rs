use xray_ogf::{
  OgfFile, OgfGeometry, OgfModelType, OgfStaticVertex, OgfTextureChunk, OgfVertex, OgfVertexData, OgfVertexLinks,
};
use xrf_math::Vector3d;
use xrf_mesh::{Mesh, MeshDetailLevel, MeshSkin, MeshTangents};

use crate::xray_material_name::XrayMaterialName;
use crate::xray_mesh_error::XrayMeshError;

/// Reads the geometry of X-Ray's models.
pub struct XrayMeshImport;

impl XrayMeshImport {
  /// Returns the parts of a model that draw, in file order.
  pub fn list_parts(file: &OgfFile) -> Vec<&OgfFile> {
    match file.children.as_ref().map(|it| it.nested.as_slice()) {
      Some(nested) if !nested.is_empty() => nested.iter().collect(),
      _ => vec![file],
    }
  }

  /// Reads a part whose vertices are bound to bones, of a model with `bone_count` of them.
  ///
  /// # Errors
  ///
  /// Returns an error when the part holds no such vertices, or binds one to a bone the model does not have.
  pub fn read_skinned(part: &OgfFile, bone_count: usize) -> Result<Mesh, XrayMeshError> {
    let geometry: &OgfGeometry = Self::get_geometry(part)?;
    let vertices: &[OgfVertex] = match (&geometry.vertices, geometry.vertex_format) {
      (Some(OgfVertexData::Skinned(vertices)), _) => vertices,
      (Some(OgfVertexData::Static(_)), Some(format)) => {
        return Err(XrayMeshError::Unsupported(format!(
          "Static vertex format {format:#010x} is not packed, only skinned meshes are"
        )));
      }
      _ => return Err(Self::refuse_vertices(geometry)),
    };
    let list = |direction: fn(&OgfVertex) -> &Vector3d| -> Vec<[f32; 3]> {
      vertices.iter().map(|it| direction(it).to_array()).collect()
    };

    Ok(Mesh {
      material: Self::name_material(part),
      positions: list(|it| &it.position),
      normals: list(|it| &it.normal),
      tangents: Some(MeshTangents {
        tangents: list(|it| &it.tangent),
        binormals: list(|it| &it.binormal),
      }),
      uvs: vertices.iter().map(|it| [it.texture_u, it.texture_v]).collect(),
      indices: Self::list_indices(geometry)?,
      detail_levels: Self::list_detail_levels(part)?,
      skin: Self::read_skin(vertices, bone_count)?,
    })
  }

  /// Reads a part of a rigid object. A vertex without a normal or uvs leaves that list short.
  ///
  /// # Errors
  ///
  /// Returns an error when the part holds no such vertices.
  pub fn read_static(part: &OgfFile) -> Result<Mesh, XrayMeshError> {
    let geometry: &OgfGeometry = Self::get_geometry(part)?;
    let Some(OgfVertexData::Static(vertices)) = &geometry.vertices else {
      return Err(Self::refuse_vertices(geometry));
    };

    Ok(Mesh {
      material: Self::name_material(part),
      positions: vertices.iter().map(|it| it.position.to_array()).collect(),
      normals: vertices
        .iter()
        .map_while(|it| it.normal.map(Vector3d::to_array))
        .collect(),
      tangents: None,
      uvs: vertices.iter().map_while(Self::get_uv).collect(),
      skin: None,
      indices: Self::list_indices(geometry)?,
      detail_levels: Self::list_detail_levels(part)?,
    })
  }

  /// Returns the geometry a part holds itself; it can live in a container outside the file instead.
  fn get_geometry(part: &OgfFile) -> Result<&OgfGeometry, XrayMeshError> {
    part
      .geometry
      .as_ref()
      .ok_or_else(|| XrayMeshError::Unsupported("Carries no geometry chunk".into()))
  }

  /// Tells why a part's vertices are not read.
  fn refuse_vertices(geometry: &OgfGeometry) -> XrayMeshError {
    XrayMeshError::Unsupported(match (&geometry.vertices, geometry.vertex_format) {
      (Some(OgfVertexData::Skinned(_)), _) => "Skinned vertices are not read as static ones".into(),
      (None, Some(format)) => format!("Vertex format {format:#010x} has no known layout"),
      _ => "Carries no vertex chunk".into(),
    })
  }

  fn list_indices(geometry: &OgfGeometry) -> Result<Vec<u32>, XrayMeshError> {
    geometry
      .indices
      .as_ref()
      .map(|indices| indices.iter().copied().map(u32::from).collect())
      .ok_or_else(|| XrayMeshError::Unsupported("Carries no index chunk".into()))
  }

  /// Returns the detail table of a progressive part, and nothing for one drawn whole.
  fn list_detail_levels(part: &OgfFile) -> Result<Vec<MeshDetailLevel>, XrayMeshError> {
    if !OgfModelType::from_raw(part.header.model_type).is_some_and(OgfModelType::is_progressive) {
      return Ok(Vec::new());
    }

    part
      .swi_data
      .as_ref()
      .map(|it| it.windows.as_slice())
      .filter(|windows| !windows.is_empty())
      .map(|windows| {
        windows
          .iter()
          .map(|window| MeshDetailLevel {
            start: window.offset,
            count: u32::from(window.num_tris) * 3,
          })
          .collect()
      })
      // Drawing every index instead would draw every detail level at once.
      .ok_or_else(|| {
        XrayMeshError::Malformed(
          "Progressive geometry carries no detail table, so its full detail range is unknown".into(),
        )
      })
  }

  /// Returns the bones of every vertex, or `None` when the model or the vertices have none.
  fn read_skin(vertices: &[OgfVertex], bone_count: usize) -> Result<Option<MeshSkin>, XrayMeshError> {
    const { assert!(OgfVertexLinks::CAPACITY <= MeshSkin::LINKS) };

    if bone_count == 0 || vertices.iter().all(|it| it.links.is_empty()) {
      return Ok(None);
    }

    let mut skin: MeshSkin = MeshSkin {
      bones: Vec::with_capacity(vertices.len()),
      weights: Vec::with_capacity(vertices.len()),
    };

    for vertex in vertices {
      let mut bones: [u16; MeshSkin::LINKS] = [0; MeshSkin::LINKS];
      let mut weights: [f32; MeshSkin::LINKS] = [0.0; MeshSkin::LINKS];

      for (index, link) in vertex.links.iter().enumerate() {
        // The engine would read past its bones here.
        if usize::from(link.bone) >= bone_count {
          return Err(XrayMeshError::Malformed(format!(
            "A vertex is skinned to bone {}, and the skeleton has {bone_count}",
            link.bone
          )));
        }

        bones[index] = link.bone;
        weights[index] = link.weight;
      }

      skin.bones.push(bones);
      skin.weights.push(weights);
    }

    Ok(Some(skin))
  }

  /// Returns the name of a part's material, or `None` for a part that names no texture and shader.
  fn name_material(part: &OgfFile) -> Option<String> {
    part
      .texture
      .as_ref()
      .map(|it: &OgfTextureChunk| XrayMaterialName::from(it).to_string())
  }

  /// Returns the first set of texture coordinates of a vertex.
  fn get_uv(vertex: &OgfStaticVertex) -> Option<[f32; 2]> {
    match vertex.texture_coordinates.list_sets().next()? {
      [u, v, ..] => Some([*u, *v]),
      _ => None,
    }
  }
}
