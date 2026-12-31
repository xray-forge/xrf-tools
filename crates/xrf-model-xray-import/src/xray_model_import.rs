use xray_ogf::{OgfBoneIkData, OgfFile, OgfLodsChunk};
use xray_skeleton::SkeletonPart;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::json::mesh::Primitive;
use xrf_gltf::json::{Index, Material, Mesh, Node, Root, Skin};
use xrf_gltf::{GltfBuilder, GltfFormat};
use xrf_model_definition::ModelDefinition;
use xrf_vfs::{XrayLogicalPath, XraySearch};
use xrf_visual::{VisualPackage, VisualPacker, VisualSkipCause};

use crate::clip::model_clips::ModelClips;
use crate::definition::bank_parts::BankParts;
use crate::definition::definition_name::DefinitionName;
use crate::definition::model_bones::ModelBones;
use crate::definition::model_reader::ModelReader;
use crate::definition::played_banks::PlayedBanks;
use crate::definition::rig_reader::RigReader;
use crate::hit_shape::model_shapes::ModelShapes;
use crate::imported_model::ImportedModel;
use crate::mesh::model_geometry::ModelGeometry;
use crate::mesh::model_key::ModelKey;
use crate::mesh::model_materials::ModelMaterials;
use crate::model_place::ModelPlace;
use crate::model_skeleton::ModelSkeleton;

/// Turns X-Ray models into glTF ones, finding their textures and motion banks in a mounted search.
pub struct XrayModelImport<'a> {
  search: &'a XraySearch,
  format: GltfFormat,
  banks: BankParts,
}

impl<'a> XrayModelImport<'a> {
  /// Creates an import that finds textures and motion banks in `search`, and writes models in `format`.
  pub fn new(search: &'a XraySearch, format: GltfFormat) -> Self {
    Self {
      search,
      format,
      banks: BankParts::default(),
    }
  }

  /// Imports the model held in `ogf`, whose place in its tree is `source`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file does not read, or holds a part or a bone that glTF cannot take whole.
  pub fn import(&self, ogf: Vec<u8>, source: &XrayLogicalPath) -> XrfResult<ImportedModel> {
    let file: OgfFile = OgfFile::read_from_bytes(ogf)?;
    let package: VisualPackage = VisualPacker::pack(&file);
    let prefix: String = ModelPlace::name_prefix(source);
    let path: XrayLogicalPath = ModelPlace::name_gltf(source, self.format)?;
    let mut builder: GltfBuilder = GltfBuilder::new(ModelPlace::GENERATOR);
    let mut materials: ModelMaterials<'_> = ModelMaterials::new(self.search, &path);
    let mut primitives: Vec<Primitive> = Vec::with_capacity(package.description.submeshes.len());
    let mut vertices: usize = 0;
    let mut triangles: usize = 0;
    let mut repaired_vertices: usize = 0;

    Self::check_parts(&package)?;

    for part in package.list_drawn() {
      let geometry: ModelGeometry = ModelGeometry::read(part.geometry.get_default_level(), part.mesh)
        .map_err(|error| XrfError::invalid(format!("Part {} cannot be imported: {error}", part.submesh.index)))?;

      vertices += geometry.vertices.len();
      triangles += geometry.indices.len() / 3;
      repaired_vertices += geometry.repaired;

      let material: Index<Material> = materials.describe(&mut builder, part.submesh)?;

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
    let bones: ModelBones<'_> = ModelBones::new(&package.description.bones);
    let binds: &[OgfBoneIkData] = file.ik_data.as_ref().map_or(&[], |it| &it.bones);
    let shapes: ModelShapes = ModelShapes::push_into(&mut builder, &bones, binds);
    let skeleton: ModelSkeleton = ModelSkeleton::push_into(&mut builder, &bones, &shapes.nodes)?;
    let mut clips: Option<ModelClips> = file
      .motions
      .as_ref()
      .map(|bank| -> XrfResult<ModelClips> {
        let mut clips: ModelClips = ModelClips::new(prefix, &skeleton, &bones, &bank.parts)?;
        let names: Vec<&str> = bank.list_motion_names().collect();

        for (motion, name) in bank.motions.iter().zip(DefinitionName::clean_all(&names)) {
          clips.push(&mut builder, motion, &name)?;
        }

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

    let key: [u8; 16] = ModelKey {
      mesh,
      nodes: [drawn, root],
    }
    .compute(&builder)?;
    let definition_name: String = DefinitionName::of_file(&path);
    let mut played: PlayedBanks = PlayedBanks::find(file.kinematics, source, self.search, &self.banks);
    let mut parts: &[SkeletonPart] = &played.parts;

    if let Some(bank) = &file.motions {
      parts = &bank.parts;
      played.clip_sets.insert(0, definition_name.clone());
    }

    let rig: RigReader = RigReader::read(&bones, binds, parts);

    Ok(ImportedModel {
      key,
      materials: Self::list_materials(&builder, mesh),
      content: builder.into_content(root, self.format, name)?,
      definition: ModelDefinition {
        source: path.as_str().to_owned(),
        material_remaps: Vec::new(),
        rig: None,
        clip_sets: played.clip_sets,
        distant_model: file
          .lods
          .as_ref()
          .map(OgfLodsChunk::get_visual_name)
          .filter(|it| !it.trim().is_empty())
          .map(DefinitionName::of_reference),
        provenance: file
          .description
          .as_ref()
          .and_then(|it| it.as_ref().ok())
          .map(ModelReader::read_provenance)
          .unwrap_or_default(),
      },
      name: definition_name,
      rig: rig.rig,
      skipped_joints: rig.skipped,
      missing_banks: played.missing,
      user_data: file
        .user_data
        .as_ref()
        .and_then(|it| ModelReader::read_user_data(&it.user_data)),
      vertices,
      triangles,
      repaired_vertices,
      shapes: shapes.count(),
      skipped_shapes: shapes.skipped,
      skipped_translations: clips
        .as_mut()
        .map(|it| std::mem::take(&mut it.skipped_translations))
        .unwrap_or_default(),
      clip_set: clips.map(|it| it.into_set(&path)),
      missing_textures: materials.missing,
      textures: materials.textures,
      path,
    })
  }

  /// Lists the name of the material of each part of `mesh`.
  fn list_materials(builder: &GltfBuilder, mesh: Index<Mesh>) -> Vec<String> {
    let document: &Root = builder.get_document();

    document.meshes[mesh.value()]
      .primitives
      .iter()
      .filter_map(|it| document.materials[it.material?.value()].name.clone())
      .collect()
  }

  /// Checks that every part of a model can be drawn.
  fn check_parts(package: &VisualPackage) -> XrfResult {
    match package
      .description
      .submeshes
      .iter()
      .find_map(|submesh| submesh.skipped().map(|skip| (submesh.index, skip)))
    {
      Some((index, (cause, reason))) => Err(XrfError::invalid(format!(
        "Part {index} cannot be imported: its geometry is {}: {reason}",
        match cause {
          VisualSkipCause::Unsupported => "of an unsupported kind",
          VisualSkipCause::Malformed => "malformed",
        }
      ))),
      None => Ok(()),
    }
  }

  /// Returns the place of the file written for a model or a motion bank at `path`: the source's with the extension of
  /// `format`, under `models` in place of `meshes`. A large bank is written as several files in a directory of that
  /// name instead.
  ///
  /// # Errors
  ///
  /// Returns an error when the path without its extension is no path.
  pub fn name_gltf(path: &XrayLogicalPath, format: GltfFormat) -> XrfResult<XrayLogicalPath> {
    ModelPlace::name_gltf(path, format)
  }

  /// Returns the name of the definitions of a written file. Files of other places may have one name, since it holds
  /// fewer characters than a path does.
  pub fn get_definition_name(gltf: &XrayLogicalPath) -> String {
    DefinitionName::of_file(gltf)
  }

  /// Returns the place of the definitions of a written file, in the same directories below
  /// [`xrf_model_definition::ModelSchemas::DIRECTORY`].
  ///
  /// # Errors
  ///
  /// Returns an error when the path without its extension is no path.
  pub fn name_definitions(gltf: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    ModelPlace::name_definitions(gltf, "ltx")
  }

  /// Returns the place of the rig of a written model, beside its definitions. It has a file of its own, since other
  /// models may use it.
  ///
  /// # Errors
  ///
  /// Returns an error when the path without its extension is no path.
  pub fn name_rig(gltf: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    ModelPlace::name_definitions(gltf, "rig.ltx")
  }

  /// Returns the place of the user data of a written model, beside its definitions.
  ///
  /// # Errors
  ///
  /// Returns an error when the path without its extension is no path.
  pub fn name_user_data(gltf: &XrayLogicalPath) -> XrfResult<XrayLogicalPath> {
    ModelPlace::name_definitions(gltf, "user_data.ini")
  }
}
