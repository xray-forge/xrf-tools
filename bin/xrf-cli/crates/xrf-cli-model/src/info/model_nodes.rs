use xrf_collections::{BTreeMap, HashMap, HashSet};
use xrf_error::XrfResult;
use xrf_gltf::Document;
use xrf_math::glam::DAffine3;
use xrf_model_gltf_import::PlacedNode;

use crate::info::bone_order::BoneOrder;
use crate::info::model_node_report::ModelNodeReport;

/// Nodes of a glTF model's scene, and which of them are bones.
pub(crate) struct ModelNodes<'a> {
  list: Vec<PlacedNode<'a>>,
  /// Indices in the file of the nodes that a skin names.
  joints: HashSet<usize>,
}

impl<'a> ModelNodes<'a> {
  /// Finds the nodes of the scene that `document` shows, none without a scene.
  ///
  /// # Errors
  ///
  /// Returns an error for a node that is in the scene twice.
  pub(crate) fn read(document: &'a Document) -> XrfResult<Self> {
    Ok(Self {
      list: document
        .default_scene()
        .or_else(|| document.scenes().next())
        .map(|it| PlacedNode::list_scene(&it))
        .transpose()?
        .unwrap_or_default(),
      joints: document
        .skins()
        .flat_map(|it| it.joints().map(|it| it.index()).collect::<Vec<usize>>())
        .collect(),
    })
  }

  /// Lists the nodes that have a mesh, by their places among the nodes.
  pub(crate) fn list_meshes(&self) -> impl Iterator<Item = usize> {
    (0..self.list.len()).filter(|it| self.list[*it].node.mesh().is_some())
  }

  pub(crate) fn get(&self, place: usize) -> &PlacedNode<'a> {
    &self.list[place]
  }

  /// Returns the name of the bone that the node at `place` is or is on.
  pub(crate) fn find_bone_name(&self, place: usize) -> Option<&'a str> {
    self.find_bone(Some(place)).map(|it| self.list[it].get_name())
  }

  /// Lists the nodes that are no bones and have no mesh.
  pub(crate) fn list_others(&self) -> Vec<ModelNodeReport> {
    (0..self.list.len())
      .filter(|it| !self.is_bone(*it) && self.list[*it].node.mesh().is_none())
      .map(|it| self.describe(it, 0))
      .collect()
  }

  /// Lists the bones as a tree: each before those under it, which are in the order of their names.
  pub(crate) fn list_bones(&self) -> Vec<ModelNodeReport> {
    // A bone is ordered by those above it, then by its own order among the others.
    let mut paths: HashMap<usize, Vec<BoneOrder>> = HashMap::default();
    let mut bones: BTreeMap<Vec<BoneOrder>, ModelNodeReport> = BTreeMap::new();

    for place in (0..self.list.len()).filter(|it| self.is_bone(*it)) {
      let mut path: Vec<BoneOrder> = self
        .find_bone(self.list[place].parent)
        .map(|it| paths[&it].clone())
        .unwrap_or_default();
      let bone: ModelNodeReport = self.describe(place, path.len());

      path.push(BoneOrder {
        name: bone.name.clone(),
        line: bone.format_bone(),
        place,
      });
      paths.insert(place, path.clone());
      bones.insert(path, bone);
    }

    bones.into_values().collect()
  }

  fn is_bone(&self, place: usize) -> bool {
    self.joints.contains(&self.list[place].node.index())
  }

  /// Finds the nearest bone from the node at `place` upwards.
  fn find_bone(&self, place: Option<usize>) -> Option<usize> {
    std::iter::successors(place, |it| self.list[*it].parent).find(|it| self.is_bone(*it))
  }

  /// Creates the report of the node at `place`, which has `depth` bones above it.
  fn describe(&self, place: usize, depth: usize) -> ModelNodeReport {
    let placed: &PlacedNode<'_> = &self.list[place];
    let bone: Option<&PlacedNode<'_>> = self.find_bone(placed.parent).map(|it| &self.list[it]);
    let stands: DAffine3 = bone.map_or(placed.place, |it| it.place.inverse() * placed.place);

    ModelNodeReport::new(placed.get_name(), bone.map(PlacedNode::get_name), depth, &stands)
  }
}
