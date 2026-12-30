use xray_ogf::{OgfBone, OgfBoneIkData};
use xrf_skeleton::Skeleton;
use xrf_skeleton_xray_import::XraySkeletonImport;

use crate::data::visual::skeleton::bind_transform::BindTransform;
use crate::data::visual::skeleton::visual_bone::VisualBone;
use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::data::visual::skeleton::visual_transform::VisualTransform;

/// Converts a visual's bones into the renderer's skeleton and its bind pose.
pub struct VisualSkeleton;

impl VisualSkeleton {
  /// Returns the bind pose of `bones`, or `None` for no bones or one that has no bind transform.
  pub fn get_rest_pose(bones: &[VisualBone]) -> Option<VisualRestPose> {
    VisualRestPose::new(
      bones.iter().map(|it| it.name.clone()).collect(),
      bones
        .iter()
        .map(|it| it.bind_transform.clone())
        .collect::<Option<Vec<VisualTransform>>>()?,
    )
  }

  /// Converts a skeleton into the renderer's.
  pub fn convert_skeleton(skeleton: &Skeleton) -> Vec<VisualBone> {
    let locals: Vec<BindTransform> = skeleton.bones.iter().map(|it| BindTransform::from(&it.bind)).collect();
    let parents: Vec<Option<usize>> = skeleton.bones.iter().map(|it| it.parent).collect();

    skeleton
      .bones
      .iter()
      .zip(BindTransform::compose_chain(&locals, &parents))
      .map(|(bone, bind)| VisualBone {
        name: bone.name.clone(),
        parent: bone
          .parent
          .map(|it| skeleton.bones[it].name.clone())
          .unwrap_or_default(),
        parent_index: bone.parent.map(|it| it as u32),
        bind_transform: bind.as_ref().map(BindTransform::to_renderer_space),
      })
      .collect()
  }

  /// Converts bones into the renderer's skeleton, with bind transforms when `ik_data` has one record per bone.
  pub fn convert_bones(bones: &[OgfBone], ik_data: Option<&[OgfBoneIkData]>) -> Vec<VisualBone> {
    // The engine reads one IK record per bone, in bone order (`SkeletonCustom.cpp`), so other lengths cannot be paired.
    let binds: Option<&[OgfBoneIkData]> = ik_data.filter(|it| it.len() == bones.len());
    let parents: Vec<Option<usize>> = XraySkeletonImport::resolve_parents(bones);
    let model: Vec<Option<BindTransform>> = match binds {
      Some(binds) => {
        let locals: Vec<BindTransform> = binds
          .iter()
          .map(|it| BindTransform::from_bind(&it.bind_rotation, &it.bind_position))
          .collect();

        BindTransform::compose_chain(&locals, &parents)
      }
      None => vec![None; bones.len()],
    };

    bones
      .iter()
      .enumerate()
      .map(|(index, bone)| VisualBone {
        name: bone.name.clone(),
        parent: bone.parent.clone(),
        parent_index: parents[index].map(|it| it as u32),
        bind_transform: model[index].as_ref().map(BindTransform::to_renderer_space),
      })
      .collect()
  }
}
