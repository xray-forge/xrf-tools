use xray_editable_level::{EditableCustomObject, EditableObjectPart, EditableObjectTransform, EditableParticleObject};
use xray_level::{LevelPsStaticFile, LevelPsStaticPlacement};
use xrf_error::{XrfError, XrfResult};

use crate::level_decompile_context::LevelDecompileContext;

/// Converts planted particle effects between the scene's `ps.part` and `level.ps_static`.
pub struct LevelParticleConversion;

impl LevelParticleConversion {
  /// Decompiles `level.ps_static` into the particle part, each object named after its effect.
  ///
  /// An effect of a version 0 file, which keeps no game modes, plays in all of them.
  ///
  /// # Errors
  ///
  /// Returns an error naming a placement whose matrix is not a transform the editor can save.
  pub fn decompile(
    file: &LevelPsStaticFile,
    context: &mut LevelDecompileContext,
  ) -> XrfResult<EditableObjectPart<EditableParticleObject>> {
    let objects: Vec<EditableParticleObject> = file
      .placements
      .iter()
      .enumerate()
      .map(|(index, placement)| {
        let transform: EditableObjectTransform = EditableObjectTransform::from_matrix_as_saved(&placement.transform)
          .map_err(|error| {
            XrfError::invalid(format!(
              "Static particle {index} '{}' does not stand as an object: {error}",
              placement.effect
            ))
          })?;

        Ok(EditableParticleObject {
          object: EditableCustomObject::new(context.names.get_next_after_file(&placement.effect), transform),
          reference: placement.effect.clone(),
          game_types: placement.game_types.unwrap_or(EditableParticleObject::ALL_GAME_TYPES),
        })
      })
      .collect::<XrfResult<Vec<EditableParticleObject>>>()?;

    Ok(EditableObjectPart::new(context.guid, objects))
  }

  /// Exports the part as `level.ps_static` (`EParticlesObject::ExportGame`), or returns `None` for an empty part, for
  /// which the Build writes no file.
  pub fn export(part: &EditableObjectPart<EditableParticleObject>) -> Option<LevelPsStaticFile> {
    (!part.objects.is_empty()).then(|| LevelPsStaticFile {
      version: LevelPsStaticFile::CURRENT_VERSION,
      placements: part
        .objects
        .iter()
        .map(|object| LevelPsStaticPlacement {
          game_types: Some(object.game_types),
          effect: object.reference.clone(),
          transform: object.object.transform.to_matrix(),
        })
        .collect(),
    })
  }
}
