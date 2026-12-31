use xrf_math::glam::{DAffine3, DMat3, DQuat, DVec3};
use xrf_math::{Quaternion, Vector3d};
use xrf_skeleton::ClipTrack;

use crate::game_space::GameSpace;
use crate::gltf_model_import::GltfModelImport;
use crate::placed_node::PlacedNode;
use crate::skeleton::model_bone::ModelBone;
use crate::skeleton::model_bones::ModelBones;

/// Way from the keys of a bone's node, which are against the node above it, to those of the game, which are against the
/// bone above it.
///
/// The game's bones have no scale at rest. So the scale of the bone above goes into what this one is moved by, and its
/// own out of what it is scaled by.
pub(crate) struct BoneSpace {
  /// Turn, even scale and offset of the node above in the space of the bone above.
  turn: DQuat,
  size: f64,
  offset: DVec3,
  /// Scale of the bone's node in the scene at rest, with its signs.
  scale: DVec3,
  /// Half turn that two negative numbers of that scale make, or none.
  flip: DQuat,
  /// Rotation and translation of the game's bone at rest, for a clip that has no keys of them.
  rest_rotation: Quaternion,
  rest_translation: Vector3d,
}

impl BoneSpace {
  /// Finds the space of each bone of a model, in their order. It is `None` for a bone under an uneven or mirroring
  /// scale, which would shear it as it turns.
  pub(crate) fn list(model: &GltfModelImport<'_>) -> Vec<Option<Self>> {
    // Both lists are in the order of the scene.
    model
      .nodes
      .iter()
      .filter_map(|it| Some((it, model.bones.find(it.node.index())?)))
      .map(|(placed, bone)| Self::find(model, placed, model.bones.get(bone)))
      .collect()
  }

  fn find(model: &GltfModelImport<'_>, placed: &PlacedNode<'_>, bone: &ModelBone<'_>) -> Option<Self> {
    let node: DAffine3 = placed.parent.map_or(DAffine3::IDENTITY, |it| model.nodes[it].place);
    let to_parent: DAffine3 = bone
      .parent
      .map_or(DAffine3::IDENTITY, |it| model.bones.get(it).rest.inverse());
    let above: DAffine3 = to_parent * node;
    let rest: DAffine3 = to_parent * bone.rest;
    let size: f64 = above.matrix3.x_axis.length();
    let turn: DMat3 = above.matrix3 * size.recip();

    if !ModelBones::is_turn(&turn) {
      return None;
    }

    let (_, _, scale) = placed.node.transform().decomposed();
    // Neither the node nor what is above it is a mirror image, so none of these is negative, or two are.
    let signs: DVec3 = DVec3::from(scale.map(f64::from)).signum();
    let place: &DMat3 = &bone.place.matrix3;

    Some(Self {
      turn: DQuat::from_mat3(&turn).normalize(),
      size,
      offset: above.translation,
      scale: DVec3::new(place.x_axis.length(), place.y_axis.length(), place.z_axis.length()) * signs,
      flip: DQuat::from_mat3(&DMat3::from_diagonal(signs)).normalize(),
      rest_rotation: GameSpace::mirror_rotation(DQuat::from_mat3(&rest.matrix3).normalize()),
      rest_translation: GameSpace::mirror_vector(rest.translation).into(),
    })
  }

  /// Takes a turn of the node to one of the game's bone.
  pub(crate) fn turn(&self, turn: DQuat) -> Quaternion {
    GameSpace::mirror_rotation(self.turn * turn * self.flip)
  }

  /// Takes a place of the node to one of the game's bone.
  pub(crate) fn place(&self, place: DVec3) -> Vector3d {
    GameSpace::mirror_vector(self.offset + self.turn * (place * self.size)).into()
  }

  /// Takes a scale of the node to one of the game's bone, which is one at rest.
  pub(crate) fn resize(&self, scale: DVec3) -> Vector3d {
    (scale * self.size / self.scale).as_vec3().to_array().into()
  }

  /// Gives a track that turns or moves the bone the other of the two as it is at rest.
  pub(crate) fn complete(&self, track: &mut ClipTrack) {
    if track.rotations.is_empty() {
      track.rotations.push(self.rest_rotation);
    }

    if track.translations.is_empty() {
      track.translations.push(self.rest_translation);
    }
  }
}
