use xray_ogf::{OgfBone, OgfBoneIkData, OgfFile};
use xrf_skeleton_xray_import::XraySkeletonImport;

use crate::data::visual::skeleton::bind_transform::BindTransform;
use crate::data::visual::skeleton::visual_bone::VisualBone;
use crate::data::visual::skeleton::visual_rest_pose::VisualRestPose;
use crate::data::visual::skeleton::visual_transform::VisualTransform;

/// Converts a visual's bones into the renderer's skeleton and its bind pose.
pub struct VisualSkeleton;

impl VisualSkeleton {
  /// Returns the bind pose, or `None` for a visual without bones or with a bone that has no bind transform.
  pub fn get_rest_pose(file: &OgfFile) -> Option<VisualRestPose> {
    let bones: Vec<VisualBone> = Self::convert_bones(
      &file.bones.as_ref()?.bones,
      file.ik_data.as_ref().map(|it| it.bones.as_slice()),
    );

    VisualRestPose::new(
      bones.iter().map(|it| it.name.clone()).collect(),
      bones
        .iter()
        .map(|it| it.bind_transform.clone())
        .collect::<Option<Vec<VisualTransform>>>()?,
    )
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
