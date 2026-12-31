use std::collections::hash_map::Entry;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::json::mesh::{Mode, Semantic};
use xrf_gltf::{Document, GltfFile, Primitive};
use xrf_math::glam::{DAffine3, DMat3, DVec3};
use xrf_mesh::{Mesh, MeshSkin};
use xrf_skeleton::Skeleton;

use crate::game_space::GameSpace;
use crate::mesh::gltf_material_name::GltfMaterialName;
use crate::mesh::model_skin::ModelSkin;
use crate::mesh::part_arrays::PartArrays;
use crate::placed_node::PlacedNode;
use crate::skeleton::hit_shape_reader::HitShapeReader;
use crate::skeleton::model_bones::ModelBones;

/// Reads the model of a glTF file into the types the game draws it from.
pub struct GltfModelImport<'a> {
  file: &'a GltfFile,
  /// Nodes of the scene, a parent before its children.
  pub(crate) nodes: Vec<PlacedNode<'a>>,
  pub(crate) bones: ModelBones<'a>,
}

impl<'a> GltfModelImport<'a> {
  /// Most array elements that a model may have: over a million triangles, and a few hundred megabytes once read. Nodes
  /// may share a mesh, so a small file could otherwise ask for any amount of memory and time.
  pub(crate) const MAX_ELEMENTS: usize = 1 << 23;

  /// Finds the nodes and the bones of the model in `file`.
  ///
  /// # Errors
  ///
  /// Returns an error when the file has no scene or too much in it, or a node or a bone of it has no one place there.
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
    })
  }

  /// Reads the parts that the scene draws, each placed as its node or its bones are. Their bones are those of
  /// [`Self::read_skeleton`].
  ///
  /// # Errors
  ///
  /// Returns an error when the file draws nothing, or a part of it cannot be drawn as it is written.
  pub fn read_meshes(&self) -> XrfResult<Vec<Mesh>> {
    let mut skins: HashMap<usize, ModelSkin> = HashMap::default();
    let mut meshes: Vec<Mesh> = Vec::new();

    for (index, placed) in self.nodes.iter().enumerate() {
      if !placed.is_hit_shape() {
        self
          .read_node(index, &mut skins, &mut meshes)
          .map_err(|error| placed.refuse(error))?;
      }
    }

    if meshes.is_empty() {
      return Err(XrfError::invalid("The glTF file has nothing to draw in its scene"));
    }

    Ok(meshes)
  }

  /// Reads the bones of the model with their hit shapes, none for a rigid one.
  ///
  /// A glTF file does not tell their surfaces, masses and joints.
  ///
  /// # Errors
  ///
  /// Returns an error for a hit shape that is under no bone, is the second of one, or has no form.
  pub fn read_skeleton(&self) -> XrfResult<Skeleton> {
    let mut skeleton: Skeleton = self.bones.create_skeleton();

    for placed in self.nodes.iter().filter(|it| it.is_hit_shape()) {
      let bone: usize = placed
        .parent
        .and_then(|it| self.bones.find(self.nodes[it].node.index()))
        .ok_or_else(|| placed.refuse("is under no bone"))?;
      let shape =
        HitShapeReader::read(self.file, placed, &self.bones.get(bone).rest).map_err(|error| placed.refuse(error))?;

      if skeleton.bones[bone].shape.replace(shape).is_some() {
        return Err(placed.refuse("is the second hit shape of its bone"));
      }
    }

    Ok(skeleton)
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

  /// Appends the parts of the node at `index` to `meshes`. An error is phrased with the node as the subject.
  ///
  /// Keeps each skin in `skins` by its index in the file, since the meshes of a model often share one.
  fn read_node(
    &self,
    index: usize,
    skins: &mut HashMap<usize, ModelSkin>,
    meshes: &mut Vec<Mesh>,
  ) -> Result<(), String> {
    let placed: &PlacedNode<'_> = &self.nodes[index];
    let Some(mesh) = placed.node.mesh() else {
      return Ok(());
    };
    let skin: Option<&ModelSkin> = match placed.node.skin() {
      Some(skin) => Some(match skins.entry(skin.index()) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => entry.insert(ModelSkin::read(self.file, &skin, &self.bones)?),
      }),
      None => None,
    };
    let place: &DAffine3 = skin.map_or(&placed.place, |it| &it.place);

    if !place.matrix3.determinant().is_normal() {
      return Err(String::from("is scaled to nothing"));
    }

    for part in mesh.primitives() {
      let arrays: PartArrays<'_> = PartArrays { file: self.file, part };
      let mut mesh: Mesh = Self::read_part(&arrays, place)?;

      mesh.skin = match skin {
        Some(skin) => Some(skin.read_part(&arrays)?),
        None => self.bind_rigid(index, mesh.positions.len())?,
      };
      meshes.push(mesh);
    }

    Ok(())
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
  fn read_part(arrays: &PartArrays<'_>, place: &DAffine3) -> Result<Mesh, String> {
    let part: &Primitive<'_> = &arrays.part;

    if part.mode() != Mode::Triangles {
      return Err(String::from("has a part that is no list of triangles"));
    }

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
      material: part
        .material()
        .name()
        .map(|it| GltfMaterialName::strip_copy_number(it).to_owned()),
      positions,
      normals: normals
        .into_iter()
        .map(|it| GameSpace::mirror_vector((turn * Self::widen(it)).normalize_or_zero()))
        .collect(),
      tangents: None,
      uvs: arrays.read_vectors(&Semantic::TexCoords(0), "texture coordinates")?,
      skin: None,
      indices,
      detail_levels: Vec::new(),
    })
  }

  fn widen([x, y, z]: [f32; 3]) -> DVec3 {
    DVec3::new(x.into(), y.into(), z.into())
  }
}
