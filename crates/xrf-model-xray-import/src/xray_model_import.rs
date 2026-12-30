use xray_ogf::{OgfBoneIkData, OgfFile};
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::GltfBuilder;
use xrf_gltf::json::mesh::Primitive;
use xrf_gltf::json::{Index, Material, Mesh, Node, Skin};
use xrf_vfs::{XrayLogicalPath, XraySearch};
use xrf_visual::{VisualBone, VisualPackage, VisualPacker, VisualSkipCause, VisualSubmesh, VisualSubmeshContent};

use crate::clip::model_clips::ModelClips;
use crate::hit_shape::model_shapes::ModelShapes;
use crate::imported_model::ImportedModel;
use crate::mesh::model_geometry::ModelGeometry;
use crate::mesh::model_materials::ModelMaterials;
use crate::model_place::ModelPlace;
use crate::model_skeleton::ModelSkeleton;

/// Turns X-Ray models into glTF ones, finding their textures in a mounted search.
pub struct XrayModelImport<'a> {
  search: &'a XraySearch,
}

impl<'a> XrayModelImport<'a> {
  /// Creates an import that finds textures in `search`.
  pub fn new(search: &'a XraySearch) -> Self {
    Self { search }
  }

  /// Imports the model held in `ogf`, whose place in its tree is `path`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read, or holds a part or a bone that glTF cannot take whole.
  pub fn import(&self, ogf: Vec<u8>, path: &XrayLogicalPath) -> XrfResult<ImportedModel> {
    let file: OgfFile = OgfFile::read_from_bytes(ogf)?;
    let package: VisualPackage = VisualPacker::pack(&file);
    let prefix: String = ModelPlace::name_prefix(path);
    let path: XrayLogicalPath = ModelPlace::name_glb(path)?;
    let mut builder: GltfBuilder = GltfBuilder::new(ModelPlace::GENERATOR);
    let mut materials: ModelMaterials<'_> = ModelMaterials::new(self.search, &path);
    let mut primitives: Vec<Primitive> = Vec::with_capacity(package.description.submeshes.len());
    let mut vertices: usize = 0;
    let mut triangles: usize = 0;
    let mut repaired_vertices: usize = 0;

    for submesh in &package.description.submeshes {
      let geometry: ModelGeometry = Self::read_part(&package, submesh)
        .map_err(|error| XrfError::invalid(format!("Part {} cannot be imported: {error}", submesh.index)))?;

      vertices += geometry.vertices.len();
      triangles += geometry.indices.len() / 3;
      repaired_vertices += geometry.repaired;

      let material: Index<Material> = materials.describe(&mut builder, submesh)?;

      primitives.push(geometry.push_into(&mut builder, material));
    }

    if primitives.is_empty() {
      return Err(XrfError::invalid("The model has no parts to draw"));
    }

    let name: &str = ModelPlace::get_stem(&path);
    let mesh: Index<Mesh> = builder.push(Mesh {
      extensions: None,
      extras: Default::default(),
      name: Some(name.to_owned()),
      primitives,
      weights: None,
    });
    let bones: &[VisualBone] = &package.description.bones;
    let binds: &[OgfBoneIkData] = file.ik_data.as_ref().map_or(&[], |it| &it.bones);
    let shapes: ModelShapes = ModelShapes::push_into(&mut builder, bones, binds);
    let skeleton: ModelSkeleton = ModelSkeleton::push_into(&mut builder, bones, &shapes.nodes)?;
    let clips: Option<ModelClips> = file
      .motions
      .as_ref()
      .map(|bank| -> XrfResult<ModelClips> {
        let mut clips: ModelClips = ModelClips::new(prefix, &skeleton, bones, &bank.parts)?;

        bank.motions.iter().try_for_each(|it| clips.push(&mut builder, it))?;

        Ok(clips)
      })
      .transpose()?;
    let skin: Option<Index<Skin>> = skeleton.skin;
    let drawn: Index<Node> = builder.push(Node {
      mesh: Some(mesh),
      name: Some(format!("{name}_mesh")),
      skin,
      ..Node::default()
    });
    let mut children: Vec<Index<Node>> = skeleton.roots;

    children.push(drawn);

    let root: Index<Node> = builder.push(Node {
      children: Some(children),
      // Not the bare name, which a bone may have.
      name: Some(format!("{name}_model")),
      ..Node::default()
    });

    Ok(ImportedModel {
      bytes: builder.into_glb(root)?,
      vertices,
      triangles,
      repaired_vertices,
      shapes: shapes.count(),
      skipped_shapes: shapes.skipped,
      clips: clips.as_ref().map_or(0, ModelClips::count),
      skipped_translations: clips.map(|it| it.skipped_translations).unwrap_or_default(),
      missing_textures: materials.missing,
      textures: materials.textures,
      path,
    })
  }

  /// Decodes the geometry of one part, or tells why it has none.
  fn read_part(package: &VisualPackage, submesh: &VisualSubmesh) -> XrfResult<ModelGeometry> {
    match &submesh.content {
      VisualSubmeshContent::Packed { geometry } => ModelGeometry::read(geometry, &package.buffer),
      VisualSubmeshContent::Skipped { cause, reason } => Err(XrfError::invalid(format!(
        "its geometry is {}: {reason}",
        match cause {
          VisualSkipCause::Unsupported => "of an unsupported kind",
          VisualSkipCause::Malformed => "malformed",
        }
      ))),
    }
  }

  /// Returns the place of the file written for a model or a motion bank at `path`: the source's, with the glTF
  /// extension. A large bank is written as several files in a directory of that name instead.
  ///
  /// # Errors
  ///
  /// Returns an error when the path without its extension is no path.
  pub fn name_glb(path: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    ModelPlace::name_glb(path)
  }
}
