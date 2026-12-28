use xray_editable_object::EditableObjectFile;
use xray_object_rawdata::{ObjectCompileOptions, ObjectCompileSource, ObjectCompiler};
use xray_ogf::{OgfFile, OgfGeometry, OgfModelType, OgfStaticVertex, OgfVertexData};
use xrf_error::XrfResult;
use xrf_visual::{
  VisualMesh, VisualMotions, VisualPackage, VisualPacker, convert_declared_bounds, convert_uvs, convert_vector,
};

/// SDK editable object compiled as the Actor Editor's `Export OGF` writes it and packed as a model, so it draws as the
/// game would draw it.
pub struct ObjectVisual {
  /// Packed model in renderer space: a rigid object in its own space, a skeleton in its bind pose with its skin.
  pub package: VisualPackage,
  /// Data for posing a skeleton, or `None` for an object without a bind pose.
  pub motions: Option<VisualMotions>,
}

impl ObjectVisual {
  /// Compiles `object` to an OGF file, reads the file back and packs it, so the renderer gets only what the file keeps.
  ///
  /// # Errors
  ///
  /// Returns an error when the object does not compile or its compiled file does not read back.
  pub fn compile(
    object: &EditableObjectFile,
    source: &ObjectCompileSource,
    options: &ObjectCompileOptions,
  ) -> XrfResult<Self> {
    let file: OgfFile = ObjectCompiler::compile_with(object, source, options)
      .and_then(|compiled| OgfFile::read_from_bytes(compiled.bytes))?;

    Ok(Self {
      package: Self::pack(&file),
      motions: VisualMotions::of(&file),
    })
  }

  /// Packs the compiled file. `VisualPacker::pack` packs only skinned vertices, so a rigid object's parts are packed
  /// here as meshes, with tangents derived from their uvs.
  fn pack(file: &OgfFile) -> VisualPackage {
    let Some(meshes) = Self::list_static_meshes(file) else {
      return VisualPacker::pack(file);
    };
    let mut package: VisualPackage = VisualPacker::pack_meshes(&meshes);

    package.description.version = file.header.version;
    package.description.model_type = file.header.model_type;
    package.description.model_type_label = OgfModelType::label(file.header.model_type);
    package.description.shader_id = file.header.shader_id;
    package.description.source_file = file
      .get_description()
      .map(|description| description.source_file.clone())
      .filter(|source_file| !source_file.is_empty());
    package.description.declared_bounds =
      convert_declared_bounds(&file.header.bounding_box, &file.header.bounding_sphere);

    package
  }

  /// Lists each part as a renderer-space mesh in file order, or `None` when a part holds no static vertices.
  fn list_static_meshes(file: &OgfFile) -> Option<Vec<VisualMesh>> {
    let parts: Vec<&OgfFile> = match file.children.as_ref().map(|children| children.nested.as_slice()) {
      Some(nested) if !nested.is_empty() => nested.iter().collect(),
      _ => vec![file],
    };

    parts.into_iter().map(Self::read_static_mesh).collect()
  }

  /// Reads one part as a renderer-space mesh, mirroring `z` and reversing the winding. A vertex without a normal or uvs
  /// leaves that attribute short, which packing refuses as malformed.
  fn read_static_mesh(part: &OgfFile) -> Option<VisualMesh> {
    let geometry: &OgfGeometry = part.geometry.as_ref()?;
    let Some(OgfVertexData::Static(vertices)) = &geometry.vertices else {
      return None;
    };
    let mut indices: Vec<u16> = geometry.indices.clone().unwrap_or_default();

    for triangle in indices.as_chunks_mut::<3>().0 {
      triangle.swap(1, 2);
    }

    Some(VisualMesh {
      texture_name: part.texture.as_ref().map(|texture| texture.texture_name.clone()),
      shader_name: part.texture.as_ref().map(|texture| texture.shader_name.clone()),
      positions: vertices
        .iter()
        .map(|vertex| convert_vector(&vertex.position).to_array())
        .collect(),
      normals: vertices
        .iter()
        .map_while(|vertex| vertex.normal.as_ref().map(|normal| convert_vector(normal).to_array()))
        .collect(),
      uvs: vertices.iter().map_while(Self::get_uv).collect(),
      indices,
    })
  }

  /// Returns the first uv set of a static vertex.
  fn get_uv(vertex: &OgfStaticVertex) -> Option<[f32; 2]> {
    match vertex.texture_coordinates.list_sets().next()? {
      [u, v, ..] => {
        let (u, v) = convert_uvs(*u, *v);

        Some([u, v])
      }
      _ => None,
    }
  }
}
