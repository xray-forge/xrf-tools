use xrf_collections::HashMap;
use xrf_collections::hash_map::Entry;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::json::mesh::{Mode, Semantic};
use xrf_gltf::{Document, GltfFile, Material, Node, Primitive};
use xrf_math::glam::{DAffine3, DMat3, DVec3};
use xrf_mesh::{Mesh, MeshSkin};
use xrf_model_definition::{HitShapeKind, MaterialRemap, RigDefinition};
use xrf_skeleton::{HitShape, Skeleton};

use crate::game_space::GameSpace;
use crate::mesh::gltf_material_name::GltfMaterialName;
use crate::mesh::model_part::ModelPart;
use crate::mesh::model_skin::ModelSkin;
use crate::mesh::part_arrays::PartArrays;
use crate::placed_node::PlacedNode;
use crate::skeleton::hit_shape_reader::HitShapeReader;
use crate::skeleton::model_bones::ModelBones;
use crate::skeleton::rig_bone_reader::RigBoneReader;

/// Reads the model of a glTF file into the types the game draws it from.
pub struct GltfModelImport<'a> {
  pub(crate) file: &'a GltfFile,
  /// Nodes of the scene, a parent before its children.
  pub(crate) nodes: Vec<PlacedNode<'a>>,
  pub(crate) bones: ModelBones<'a>,
  /// Materials drawn in place of those in the file.
  material_remaps: &'a [MaterialRemap],
  rig: Option<&'a RigDefinition>,
}

impl<'a> GltfModelImport<'a> {
  /// Most array elements that a model may have: over a million triangles, and a few hundred megabytes once read. Nodes
  /// may share a mesh, so a small file could otherwise ask for any amount of memory and time.
  pub(crate) const MAX_ELEMENTS: usize = 1 << 23;

  /// Finds the nodes and the bones of the model in `file`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file has no scene or too much in it, a node or a bone of it has no one place there,
  /// or it has several skeletons.
  pub fn new(file: &'a GltfFile) -> XrfResult<Self> {
    let document: &'a Document = file.get_document();
    let nodes: Vec<PlacedNode<'a>> = PlacedNode::list_scene(
      &document
        .default_scene()
        .or_else(|| document.scenes().next())
        .ok_or_else(|| XrfError::invalid("The glTF file has no scene, so nothing to draw"))?,
    )?;

    let elements: usize = Self::count_elements(document, &nodes);

    if elements > Self::MAX_ELEMENTS {
      return Err(XrfError::invalid(format!(
        "The glTF file has {elements} array elements in its scene, more than the {} a model may have",
        Self::MAX_ELEMENTS
      )));
    }

    Ok(Self {
      file,
      bones: ModelBones::read(document, &nodes)?,
      nodes,
      material_remaps: &[],
      rig: None,
    })
  }

  /// Draws the model with other materials in place of its own: the first of `remaps` that is from a material counts.
  pub fn with_material_remaps(self, material_remaps: &'a [MaterialRemap]) -> Self {
    Self {
      material_remaps,
      ..self
    }
  }

  /// Gives the bones what `rig` tells of those of their names, whatever the case. A bone that it does not name has no
  /// surface and no mass, and does not move against the one above.
  pub fn with_rig(self, rig: Option<&'a RigDefinition>) -> Self {
    Self { rig, ..self }
  }

  /// Lists the replacements of materials that the file does not have, which change nothing.
  pub fn list_unused_remaps(&self) -> impl Iterator<Item = &'a MaterialRemap> {
    self.material_remaps.iter().filter(|remap| {
      !self
        .file
        .get_document()
        .materials()
        .filter_map(|it| it.name())
        .any(|name| GltfMaterialName::is_called(name, &remap.from))
    })
  }

  /// Reads the parts that the scene draws, each placed as its node or its bones are. Their bones are those of
  /// [`Self::read_skeleton`].
  ///
  /// # Errors
  ///
  /// Returns an error when the file draws nothing, or a part of it cannot be drawn as it is written.
  pub fn read_parts(&self) -> XrfResult<Vec<ModelPart>> {
    let mut skins: HashMap<usize, ModelSkin> = HashMap::default();
    let mut parts: Vec<ModelPart> = Vec::new();

    for (index, placed) in self.nodes.iter().enumerate() {
      if !self.is_hit_shape(placed) {
        for part in self.read_node(index, &mut skins) {
          parts.push(part?);
        }
      }
    }

    if parts.is_empty() {
      return Err(Self::new_empty_error());
    }

    Ok(parts)
  }

  /// Reads the bones of the model with their hit shapes, none for a rigid one. Their surfaces, masses and joints are
  /// those of the rig ([`Self::with_rig`]), since a glTF file does not tell them.
  ///
  /// # Errors
  ///
  /// Returns an error for a hit shape that is under no bone, is the second of one, or is no box, sphere or cylinder.
  pub fn read_skeleton(&self) -> XrfResult<Skeleton> {
    let mut skeleton: Skeleton = self.bones.create_skeleton();

    for placed in self.nodes.iter().filter(|it| self.is_hit_shape(it)) {
      self.read_shape(placed, &mut skeleton)?;
    }

    for described in self.rig.iter().flat_map(|it| &it.bones) {
      if let Some(bone) = skeleton.find_bone(&described.name) {
        RigBoneReader::read(described, &mut skeleton.bones[bone]);
      }
    }

    Ok(skeleton)
  }

  /// Lists the first error of each part and each hit shape. [`Self::read_parts`] and [`Self::read_skeleton`] return the
  /// first of them all.
  pub fn list_errors(&self) -> Vec<XrfError> {
    let mut skeleton: Skeleton = self.bones.create_skeleton();
    let mut skins: HashMap<usize, ModelSkin> = HashMap::default();
    let mut errors: Vec<XrfError> = Vec::new();
    let mut is_drawn: bool = false;

    for (index, placed) in self.nodes.iter().enumerate() {
      if self.is_hit_shape(placed) {
        errors.extend(self.read_shape(placed, &mut skeleton).err());
      } else {
        let parts: Vec<XrfResult<ModelPart>> = self.read_node(index, &mut skins);

        is_drawn |= !parts.is_empty();
        errors.extend(parts.into_iter().filter_map(Result::err));
      }
    }

    if !is_drawn {
      errors.push(Self::new_empty_error());
    }

    errors
  }

  fn new_empty_error() -> XrfError {
    XrfError::invalid("The glTF file has nothing to draw in its scene")
  }

  /// Returns whether a node shows a hit shape, and is not drawn. A bone may have such a name for reasons of its own.
  fn is_hit_shape(&self, placed: &PlacedNode<'_>) -> bool {
    placed.get_name().starts_with(HitShapeKind::PREFIX)
      && (placed.node.mesh().is_some() || self.bones.find(placed.node.index()).is_none())
  }

  /// Gives the bone that a hit shape is on the shape.
  fn read_shape(&self, placed: &PlacedNode<'_>, skeleton: &mut Skeleton) -> XrfResult {
    let bone: usize = placed
      .parent
      .and_then(|it| self.bones.find(self.nodes[it].node.index()))
      .ok_or_else(|| placed.refuse("is under no bone"))?;
    let shape: HitShape =
      HitShapeReader::read(self.file, placed, &self.bones.get(bone).rest).map_err(|error| placed.refuse(error))?;

    match skeleton.bones[bone].shape.replace(shape) {
      Some(_) => Err(placed.refuse("is the second hit shape of its bone")),
      None => Ok(()),
    }
  }

  /// Counts the elements of the arrays that a model is read from, once for each node or skin that names them.
  fn count_elements(document: &Document, nodes: &[PlacedNode<'_>]) -> usize {
    nodes
      .iter()
      .filter_map(|it| it.node.mesh())
      .flat_map(|it| it.primitives())
      .flat_map(|it| it.attributes().map(|(_, array)| array).chain(it.indices()))
      .chain(document.skins().filter_map(|it| it.inverse_bind_matrices()))
      .fold(0, |total, array| total.saturating_add(array.count()))
  }

  /// Reads each part of the node at `index`, or the error that keeps it from being drawn. One of the node stands alone.
  ///
  /// Keeps each skin in `skins` by its index in the file, since the meshes of a model often share one.
  fn read_node(&self, index: usize, skins: &mut HashMap<usize, ModelSkin>) -> Vec<XrfResult<ModelPart>> {
    let placed: &PlacedNode<'_> = &self.nodes[index];
    let Some(mesh) = placed.node.mesh() else {
      return Vec::new();
    };
    let skin: Option<&ModelSkin> = match self.read_skin(&placed.node, skins) {
      Ok(skin) => skin,
      Err(error) => return vec![Err(placed.refuse(error))],
    };
    let place: &DAffine3 = skin.map_or(&placed.place, |it| &it.place);

    if !place.matrix3.determinant().is_normal() {
      return vec![Err(placed.refuse("is scaled to nothing"))];
    }

    mesh
      .primitives()
      .map(|part| {
        let arrays: PartArrays<'_> = PartArrays { file: self.file, part };

        self
          .read_part(&arrays, index, skin, place)
          .map_err(|error| placed.refuse(error))
      })
      .collect()
  }

  /// Finds the skin of a node in `skins`, or reads it into them. An error is phrased with the node as the subject.
  fn read_skin<'s>(
    &self,
    node: &Node<'_>,
    skins: &'s mut HashMap<usize, ModelSkin>,
  ) -> Result<Option<&'s ModelSkin>, String> {
    let Some(skin) = node.skin() else {
      return Ok(None);
    };

    Ok(Some(match skins.entry(skin.index()) {
      Entry::Occupied(entry) => entry.into_mut(),
      Entry::Vacant(entry) => entry.insert(ModelSkin::read(self.file, &skin, &self.bones)?),
    }))
  }

  /// Reads one part of the node at `index` with what moves it. An error is phrased with the node as the subject.
  fn read_part(
    &self,
    arrays: &PartArrays<'_>,
    index: usize,
    skin: Option<&ModelSkin>,
    place: &DAffine3,
  ) -> Result<ModelPart, String> {
    let mut mesh: Mesh = self.read_surface(arrays, place)?;

    mesh.skin = match skin {
      Some(skin) => Some(skin.read_part(arrays)?),
      None => self.bind_rigid(index, mesh.positions.len())?,
    };

    if !mesh.is_whole() {
      return Err(String::from("has a part whose arrays are not of as many vertices each"));
    }

    Ok(ModelPart {
      mesh,
      base_color_image: self.find_base_color_image(&arrays.part),
    })
  }

  /// Binds `count` vertices of a node without a skin to the bone it is on, or to none in a rigid model.
  fn bind_rigid(&self, index: usize, count: usize) -> Result<Option<MeshSkin>, String> {
    if self.bones.is_empty() {
      return Ok(None);
    }

    let bone: u16 = self
      .bones
      .find_above(&self.nodes, Some(index))
      .and_then(|it| it.try_into().ok())
      .ok_or_else(|| String::from("is on no bone, though the model has some"))?;

    Ok(Some(MeshSkin {
      bones: vec![[bone, 0, 0, 0]; count],
      weights: vec![[1.0, 0.0, 0.0, 0.0]; count],
    }))
  }

  /// Reads one part, at rest and without its bones.
  fn read_surface(&self, arrays: &PartArrays<'_>, place: &DAffine3) -> Result<Mesh, String> {
    let part: &Primitive<'_> = &arrays.part;

    if part.mode() != Mode::Triangles {
      return Err(String::from("has a part that is no list of triangles"));
    }

    let material: String = self.read_material(part)?;
    let positions: Vec<[f32; 3]> = arrays
      .read_vectors(&Semantic::Positions, "positions")?
      .into_iter()
      .map(|it| GameSpace::mirror_vector(place.transform_point3(Self::widen(it))))
      .collect();
    let normals: Vec<[f32; 3]> = arrays.read_vectors(&Semantic::Normals, "normals")?;

    if !positions.as_flattened().iter().all(|it| it.is_finite()) {
      return Err(String::from("is placed too far away to draw"));
    }

    // Normals stay square to a surface that its node scales unevenly.
    let turn: DMat3 = place.matrix3.inverse().transpose();
    let mut indices: Vec<u32> = arrays.read_triangles(positions.len())?;

    // The game's space is a mirror image of glTF's, and a node that mirrors its mesh undoes that.
    if place.matrix3.determinant() > 0.0 {
      for [_, second, third] in indices.as_chunks_mut::<3>().0 {
        std::mem::swap(second, third);
      }
    }

    Ok(Mesh {
      material: Some(material),
      positions,
      normals: normals
        .into_iter()
        .map(|it| GameSpace::mirror_vector((turn * Self::widen(it)).normalize_or_zero()))
        .collect(),
      tangents: None,
      uvs: arrays.read_vectors(&Semantic::TexCoords(Self::find_uv_set(part)), "texture coordinates")?,
      skin: None,
      indices,
      detail_levels: Vec::new(),
    })
  }

  /// Returns the set of texture coordinates that the base colour of a part lies on, the first without one.
  fn find_uv_set(part: &Primitive<'_>) -> u32 {
    part
      .material()
      .pbr_metallic_roughness()
      .base_color_texture()
      .map_or(0, |it| it.tex_coord())
  }

  /// Finds the first replacement of a material written as `name`.
  fn find_remap(&self, name: &str) -> Option<&'a MaterialRemap> {
    self
      .material_remaps
      .iter()
      .find(|it| GltfMaterialName::is_called(name, &it.from))
  }

  /// Finds the image that the file gives the material of a part for its base colour, none for one that is replaced.
  fn find_base_color_image(&self, part: &Primitive<'_>) -> Option<usize> {
    let material: Material<'_> = part.material();

    if material.name().is_some_and(|it| self.find_remap(it).is_some()) {
      return None;
    }

    Some(
      material
        .pbr_metallic_roughness()
        .base_color_texture()?
        .texture()
        .source()
        .index(),
    )
  }

  /// Reads the name of the material that a part is drawn with, which tells its texture and its shader.
  fn read_material(&self, part: &Primitive<'_>) -> Result<String, String> {
    let material: Material<'_> = part.material();
    let written: &str = material
      .name()
      .ok_or_else(|| String::from("has a part without a named material"))?;
    let name: &str = self
      .find_remap(written)
      .map_or_else(|| GltfMaterialName::strip_copy_number(written), |it| &it.to);

    if GltfMaterialName::find_texture(name).is_some() {
      Ok(name.to_owned())
    } else if name.starts_with(HitShapeKind::MATERIAL) {
      Err(format!(
        "has the material of a hit shape, and its name does not start with {}",
        HitShapeKind::PREFIX
      ))
    } else {
      Err(format!(
        "has a part of the material {name}, which is not named <texture>\\<shader>"
      ))
    }
  }

  fn widen([x, y, z]: [f32; 3]) -> DVec3 {
    DVec3::new(x.into(), y.into(), z.into())
  }
}
