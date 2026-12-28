use xray_editable_object::EditableBone;
use xrf_math::Obb;

use crate::object::compile::bounds::bone_boxes::BoneBoxes;
use crate::object::compile::skeleton::skeleton_split::SkeletonSplit;

/// Children of a skeleton object's OGF, in export order.
#[derive(Clone, Debug, PartialEq)]
pub struct SkeletonGeometry {
  pub splits: Vec<SkeletonSplit>,
  /// Faces left out, as counted by the Actor Editor.
  ///
  /// Degenerate faces have corners within `EPS` of each other, and duplicates pack into the vertices of an earlier
  /// face.
  pub dropped_faces: usize,
  /// Textures of splits left out because every face dropped out ("Empty split found").
  ///
  /// A breakable part refuses such a split ("Degenerate part found").
  pub emptied_textures: Vec<String>,
}

impl SkeletonGeometry {
  /// Returns the box of each of `bones` in its rest space, as stored in the OGF.
  ///
  /// It is the smallest flush box around every vertex that follows the bone, empty where none does.
  pub fn get_bone_boxes(&self, bones: &[EditableBone]) -> Vec<Obb> {
    BoneBoxes::of(bones, &self.splits)
  }
}
