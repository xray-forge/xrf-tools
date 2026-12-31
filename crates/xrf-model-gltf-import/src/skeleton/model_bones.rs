use xrf_collections::{BTreeSet, HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_gltf::Document;
use xrf_math::glam::{DAffine3, DMat3, DVec3};
use xrf_skeleton::{Bone, Skeleton};

use crate::game_space::GameSpace;
use crate::placed_node::PlacedNode;
use crate::skeleton::model_bone::ModelBone;

/// Bones that move a glTF model, in the order of the scene's nodes, so that a parent comes before its children.
#[derive(Default)]
pub(crate) struct ModelBones<'a> {
  list: Vec<ModelBone<'a>>,
  /// Place in the list of each node that is a bone, by the node's index in the file.
  by_node: HashMap<usize, usize>,
}

impl<'a> ModelBones<'a> {
  /// Largest difference of the product of two axes from that of unit axes at right angles.
  const AXIS_TOLERANCE: f64 = 1e-3;

  /// Finds the bones among the `nodes` of a scene of `document`. Every skin names bones, even one that no mesh uses:
  /// the parts of a model may all be rigid and sit on its bones.
  ///
  /// # Errors
  ///
  /// Returns an error for a bone that has no name or that of another, or is sheared or mirrored, and for a second
  /// skeleton.
  pub(crate) fn read(document: &Document, nodes: &[PlacedNode<'a>]) -> XrfResult<Self> {
    let joints: HashSet<usize> = document
      .skins()
      .flat_map(|it| it.joints().map(|it| it.index()).collect::<Vec<usize>>())
      .collect();
    let skeletons: Vec<&str> = Self::list_skeletons(document, nodes);

    if skeletons.len() > 1 {
      return Err(XrfError::invalid(format!(
        "The glTF file has {} skeletons: {}. Export one alone",
        skeletons.len(),
        skeletons.join(", ")
      )));
    }

    let mut names: HashSet<String> = HashSet::default();
    let mut bones: Self = Self::default();

    for placed in nodes {
      if !joints.contains(&placed.node.index()) {
        continue;
      }

      let name: &str = placed
        .node
        .name()
        .ok_or_else(|| XrfError::invalid("A bone has no name"))?;

      // Clips and definitions find a bone by its name, whatever its case.
      if !names.insert(name.to_lowercase()) {
        return Err(placed.refuse("is the name of two bones"));
      }

      let bone: ModelBone<'_> = ModelBone {
        name,
        parent: bones.find_above(nodes, placed.parent),
        place: placed.place,
        rest: Self::read_rest(&placed.place).ok_or_else(|| placed.refuse("is a sheared or mirrored bone"))?,
      };

      bones.by_node.insert(placed.node.index(), bones.list.len());
      bones.list.push(bone);
    }

    Ok(bones)
  }

  /// Returns the name of the topmost node of each skeleton: bones under one node at the top, or that one skin has. A
  /// second one is left by another model that was open in the same scene.
  fn list_skeletons(document: &Document, nodes: &[PlacedNode<'a>]) -> Vec<&'a str> {
    let mut tops: Vec<usize> = Vec::with_capacity(nodes.len());
    let mut places: HashMap<usize, usize> = HashMap::with_capacity(nodes.len());

    for (place, placed) in nodes.iter().enumerate() {
      tops.push(placed.parent.map_or(place, |it| tops[it]));
      places.insert(placed.node.index(), place);
    }

    // An earlier top of the same skeleton for each top, or itself for the first one.
    let mut joined: Vec<usize> = (0..nodes.len()).collect();
    let mut used: BTreeSet<usize> = BTreeSet::new();

    for skin in document.skins() {
      let mut first: Option<usize> = None;

      for top in skin
        .joints()
        .filter_map(|it| places.get(&it.index()).map(|it| tops[*it]))
      {
        let top: usize = Self::find_first(&mut joined, top);
        let other: usize = first.map_or(top, |it| Self::find_first(&mut joined, it));

        joined[top.max(other)] = top.min(other);
        first = Some(top.min(other));
        used.insert(top);
      }
    }

    used
      .into_iter()
      .filter(|it| joined[*it] == *it)
      .map(|it| nodes[it].get_name())
      .collect()
  }

  /// Follows `joined` from `place` to one that leads to itself, and shortens the way for the next time.
  fn find_first(joined: &mut [usize], mut place: usize) -> usize {
    while joined[place] != place {
      joined[place] = joined[joined[place]];
      place = joined[place];
    }

    place
  }

  pub(crate) fn is_empty(&self) -> bool {
    self.list.is_empty()
  }

  pub(crate) fn get(&self, bone: usize) -> &ModelBone<'a> {
    &self.list[bone]
  }

  /// Returns the place in the list of each node that is a bone, by the node's index in the file.
  pub(crate) fn get_nodes(&self) -> &HashMap<usize, usize> {
    &self.by_node
  }

  /// Returns the name of each bone.
  pub(crate) fn list_names(&self) -> impl Iterator<Item = &'a str> {
    self.list.iter().map(|it| it.name)
  }

  /// Finds the bone that a node of the file is.
  pub(crate) fn find(&self, node: usize) -> Option<usize> {
    self.by_node.get(&node).copied()
  }

  /// Finds the nearest bone from the node at `place` in `nodes` upwards.
  pub(crate) fn find_above(&self, nodes: &[PlacedNode<'_>], place: Option<usize>) -> Option<usize> {
    std::iter::successors(place, |it| nodes[*it].parent).find_map(|it| self.find(nodes[it].node.index()))
  }

  /// Creates the skeleton of the bones, without what a glTF file does not tell of them.
  pub(crate) fn create_skeleton(&self) -> Skeleton {
    Skeleton {
      bones: self
        .list
        .iter()
        .map(|bone| {
          let bind: DAffine3 = match bone.parent {
            Some(parent) => self.list[parent].rest.inverse() * bone.rest,
            None => bone.rest,
          };

          Bone::new(bone.name, bone.parent, GameSpace::mirror_transform(&bind))
        })
        .collect(),
    }
  }

  /// Returns whether a matrix is a rotation: neither scaled, nor sheared, nor mirrored.
  pub(crate) fn is_turn(matrix: &DMat3) -> bool {
    Self::is_square(matrix) && matrix.determinant() > 0.0
  }

  /// Returns whether the axes of a matrix are of unit length and at right angles, as those of a mirrored one may be.
  pub(crate) fn is_square(matrix: &DMat3) -> bool {
    (matrix.transpose() * *matrix).abs_diff_eq(DMat3::IDENTITY, Self::AXIS_TOLERANCE)
  }

  /// Returns the rotation and translation of a bone's place. A scale changes nothing at rest, where the skin undoes it.
  fn read_rest(place: &DAffine3) -> Option<DAffine3> {
    let [x, y, z]: [DVec3; 3] = [place.matrix3.x_axis, place.matrix3.y_axis, place.matrix3.z_axis];
    let turn: DMat3 = DMat3::from_cols(x.try_normalize()?, y.try_normalize()?, z.try_normalize()?);

    (Self::is_turn(&turn) && place.translation.is_finite()).then_some(DAffine3 {
      matrix3: turn,
      translation: place.translation,
    })
  }
}
