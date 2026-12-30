use xray_ogf::OgfBoneIkData;
use xray_skeleton::{SkeletonBoneShape, SkeletonPart};
use xrf_collections::BTreeSet;
use xrf_model_definition::{RigBone, RigDefinition, RigJoint, RigMask};

use crate::definition::definition_name::DefinitionName;
use crate::definition::joint_reader::JointReader;
use crate::definition::model_bones::ModelBones;
use crate::model_space::ModelSpace;

/// Reads the rig of a model.
#[derive(Debug, Default)]
pub(crate) struct RigReader {
  pub(crate) rig: RigDefinition,
  /// Bones whose physics was left out, being of no kind the engine knows or no numbers.
  pub(crate) skipped: Vec<String>,
}

impl RigReader {
  /// Reads the rig of `bones`, with one of `binds` for each, and a mask for each of `parts` when there are several.
  pub(crate) fn read(bones: &ModelBones<'_>, binds: &[OgfBoneIkData], parts: &[SkeletonPart]) -> Self {
    let mut read: Self = Self::default();

    for (index, bind) in binds.iter().enumerate().take(bones.names.len()) {
      let name: &str = &bones.names[index];
      let joint: Option<RigJoint> = JointReader::read(&bind.joint);
      let mut bone: RigBone = RigBone {
        name: name.to_owned(),
        surface: Some(bind.game_material.to_lowercase()).filter(|it| !it.trim().is_empty()),
        ..RigBone::default()
      };

      match joint {
        Some(joint) => {
          let has_flag = |flag: u16| bind.shape.flags & flag != 0;

          bone.mass = Some(bind.mass)
            .filter(|it| it.is_finite())
            .map_or(0.0, |it| it.max(0.0));
          bone.center_of_mass = Some(ModelSpace::mirror_vector(bind.center_of_mass))
            .filter(|it| it.is_finite())
            .unwrap_or_default()
            .to_array();
          bone.ignores_rays = has_flag(SkeletonBoneShape::NO_PICKABLE_FLAG);
          bone.ignores_physics = has_flag(SkeletonBoneShape::NO_PHYSICS_FLAG);
          bone.ignores_fog = has_flag(SkeletonBoneShape::NO_FOG_COLLIDER_FLAG);
          bone.is_removed_on_break = has_flag(SkeletonBoneShape::REMOVE_AFTER_BREAK_FLAG);

          // A root has nothing to be joined to.
          if bones.sources[index].parent_index.is_some() {
            bone.joint = joint;
          }
        }
        // The rest of such a record is what was in memory too.
        None => read.skipped.push(name.to_owned()),
      }

      read.rig.bones.push(bone);
    }

    if parts.len() > 1 {
      read.rig.masks = parts
        .iter()
        .zip(DefinitionName::of_parts(parts))
        .map(|(part, name)| {
          // Banks list the same bones in different orders, and models with the same rig share it.
          let moved: BTreeSet<usize> = part.list_bone_names().filter_map(|it| bones.find(it)).collect();

          RigMask {
            name,
            bones: moved.into_iter().map(|it| bones.names[it].clone()).collect(),
          }
        })
        .filter(|it| !it.bones.is_empty())
        .collect();
    }

    read
  }
}
