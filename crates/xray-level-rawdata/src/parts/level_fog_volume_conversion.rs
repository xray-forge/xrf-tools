use xray_editable_level::{
  EditableCustomObject, EditableFogVolumeKind, EditableFogVolumeObject, EditableObjectPart, EditableObjectTransform,
  EditableShape,
};
use xray_level::{LevelFogVolFile, LevelFogVolume};
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_math::Matrix4x4;

use crate::level_decompile_context::LevelDecompileContext;

/// Converts volumetric fog between the scene's `fog_volume.part` and `level.fog_vol`, which the Build writes for every
/// level, even without fog.
pub struct LevelFogVolumeConversion;

impl LevelFogVolumeConversion {
  /// Name prefix of a new volume, the tool's class name.
  pub const NAME_PREFIX: &'static str = "fog_volume";

  /// End of a profile, which `IWriter::w_string` writes as a line.
  pub const PROFILE_TERMINATOR: &'static str = "\r\n";

  /// Decompiles `level.fog_vol` into the fog volume part.
  ///
  /// Each body becomes a group numbered from 1: its emitter, then an occlusion volume per obstacle, at the saved
  /// transforms that compose into their matrices.
  ///
  /// # Errors
  ///
  /// Returns an error naming a body whose profile does not end in a line break, or a matrix no object can be saved at.
  pub fn decompile(
    file: &LevelFogVolFile,
    context: &mut LevelDecompileContext,
  ) -> XrfResult<EditableObjectPart<EditableFogVolumeObject>> {
    let mut objects: Vec<EditableFogVolumeObject> = Vec::new();

    for (index, (group, body)) in (1..).zip(&file.volumes).enumerate() {
      if body.terminator != Self::PROFILE_TERMINATOR {
        return Err(XrfError::invalid(format!(
          "Fog body {index} '{}' ends its profile with {:?}, not as the export writes a line",
          body.profile, body.terminator
        )));
      }

      let volume = |kind: EditableFogVolumeKind, matrix: &Matrix4x4, context: &mut LevelDecompileContext| {
        let transform: EditableObjectTransform =
          EditableObjectTransform::from_matrix_as_saved(matrix).map_err(|error| {
            XrfError::invalid(format!(
              "Fog body {index} '{}' holds a volume no object stands at: {error}",
              body.profile
            ))
          })?;

        Ok::<_, XrfError>(EditableFogVolumeObject {
          object: EditableCustomObject::new(context.names.get_next(Self::NAME_PREFIX), transform),
          shape: EditableShape::new_unit_box(),
          kind,
          group,
        })
      };

      objects.push(volume(
        EditableFogVolumeKind::Emitter {
          profile: body.profile.clone(),
        },
        &body.transform,
        context,
      )?);

      for obstacle in &body.obstacles {
        objects.push(volume(EditableFogVolumeKind::Occlusion, obstacle, context)?);
      }
    }

    Ok(EditableObjectPart::new(context.guid, objects))
  }

  /// Exports the part as `level.fog_vol`: the groups in ascending number, each its emitter and then its occlusion
  /// volumes.
  ///
  /// Occlusion volumes keep the part's order, which the editor's unstable sort leaves unspecified.
  ///
  /// # Errors
  ///
  /// Returns an error naming a group that is not one emitter and its occlusion volumes, on which the Build fails.
  pub fn export(part: &EditableObjectPart<EditableFogVolumeObject>) -> XrfResult<LevelFogVolFile> {
    let mut groups: BTreeMap<u32, Vec<&EditableFogVolumeObject>> = BTreeMap::new();

    for volume in &part.objects {
      groups.entry(volume.group).or_default().push(volume);
    }

    let volumes: Vec<LevelFogVolume> = groups
      .into_iter()
      .map(|(group, mut volumes)| {
        let grouping_error = || {
          XrfError::invalid(format!(
            "Fog volume group {group} is not one emitter and its occlusion volumes"
          ))
        };

        // Emitters first, as `sort_fog_vol` puts `fvEmitter` (0) before `fvOcclusion` (1).
        volumes.sort_by_key(|volume| volume.get_profile().is_none());

        let (emitter, obstacles) = volumes.split_first().ok_or_else(grouping_error)?;
        let profile: &str = emitter
          .get_profile()
          .filter(|_| obstacles.iter().all(|volume| volume.get_profile().is_none()))
          .ok_or_else(grouping_error)?;

        Ok(LevelFogVolume {
          profile: profile.to_owned(),
          terminator: Self::PROFILE_TERMINATOR.to_owned(),
          transform: emitter.object.transform.to_matrix(),
          obstacles: obstacles
            .iter()
            .map(|volume| volume.object.transform.to_matrix())
            .collect(),
        })
      })
      .collect::<XrfResult<Vec<LevelFogVolume>>>()?;

    Ok(LevelFogVolFile {
      version: LevelFogVolFile::CURRENT_VERSION,
      volumes,
    })
  }
}
