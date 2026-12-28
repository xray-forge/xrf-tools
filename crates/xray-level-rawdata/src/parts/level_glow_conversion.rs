use xray_editable_level::{EditableCustomObject, EditableGlowObject, EditableObjectPart, EditableObjectTransform};
use xray_level::{LevelFile, LevelShaderEntry};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::level_decompile_context::LevelDecompileContext;

/// Converts a level's compiled glows (`fsL_GLOWS`) back to the scene's `glow.part`.
///
/// The compiler keeps the position, radius and shader table row of each `b_glow` (`SceneBuilder::BuildGlow`), and drops
/// the fixed-size flag.
pub struct LevelGlowConversion;

impl LevelGlowConversion {
  /// Decompiles each glow of a level, named after its texture, with clear flags.
  ///
  /// # Errors
  ///
  /// Returns an error naming a glow whose shader row is missing or is not a shader with a texture.
  pub fn decompile(
    level: &LevelFile,
    context: &mut LevelDecompileContext,
  ) -> XrfResult<EditableObjectPart<EditableGlowObject>> {
    let shaders: &[LevelShaderEntry] = level.shaders.as_ref().map_or(&[], |chunk| &chunk.entries);
    let objects: Vec<EditableGlowObject> = level
      .get_glows()
      .iter()
      .enumerate()
      .map(|(index, glow)| {
        let (shader, texture) = match shaders.get(usize::from(glow.shader)) {
          Some(LevelShaderEntry::Reference(reference)) if !reference.textures.is_empty() => {
            (reference.shader.clone(), reference.textures[0].clone())
          }
          _ => {
            return Err(XrfError::invalid(format!(
              "Glow {index} draws with shader row {} of {}, which is no shader with a texture",
              glow.shader,
              shaders.len()
            )));
          }
        };

        Ok(EditableGlowObject {
          object: EditableCustomObject::new(
            context.names.get_next_after_file(&texture),
            EditableObjectTransform {
              position: glow.position,
              rotation: Vector3d::ZERO,
              scale: Vector3d::new(1.0, 1.0, 1.0),
            },
          ),
          radius: glow.radius,
          shader,
          texture,
          flags: 0,
        })
      })
      .collect::<XrfResult<Vec<EditableGlowObject>>>()?;

    Ok(EditableObjectPart::new(context.guid, objects))
  }
}
