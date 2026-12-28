use xray_editable_level::{EditableWallmark, EditableWallmarkSlot, EditableWallmarkTool, EditableWallmarkVertex};
use xray_level::{LevelWallmark, LevelWallmarkSlot, LevelWallmarkVertex, LevelWallmarksFile};
use xrf_error::{XrfError, XrfResult};
use xrf_math::{Aabb, Sphere};

/// Converts baked decals between the scene's `wallmark.part` and `level.wallmarks` (`ESceneWallmarkTool::Export`).
pub struct LevelWallmarkConversion;

impl LevelWallmarkConversion {
  /// Decompiles `level.wallmarks` into the wall mark tool.
  ///
  /// Each decal keeps the file's sphere, takes the box `AddWallmark` gives its fan, and is not selected. The brush's
  /// size and turn are a new tool's, since the file keeps neither.
  ///
  /// # Errors
  ///
  /// Returns an error naming a decal without vertices, which has no box.
  pub fn decompile(file: &LevelWallmarksFile) -> XrfResult<EditableWallmarkTool> {
    let tool: EditableWallmarkTool = EditableWallmarkTool::new(Vec::new());
    let slots: Vec<EditableWallmarkSlot> = file
      .slots
      .iter()
      .enumerate()
      .map(|(slot_index, slot)| {
        let marks: Vec<EditableWallmark> = slot
          .marks
          .iter()
          .enumerate()
          .map(|(index, mark)| {
            let vertices: Vec<EditableWallmarkVertex> = mark
              .vertices
              .iter()
              .map(|vertex| EditableWallmarkVertex {
                position: vertex.position,
                color: vertex.color,
                u: vertex.u,
                v: vertex.v,
              })
              .collect();
            let bbox: Aabb = EditableWallmark::get_bounds(&vertices)
              .ok_or_else(|| XrfError::invalid(format!("Wall mark {index} of slot {slot_index} has no vertex")))?
              .bbox;

            Ok(EditableWallmark {
              flags: 0,
              bbox,
              bounds: Sphere {
                center: mark.center,
                radius: mark.radius,
              },
              width: tool.mark_width,
              height: tool.mark_height,
              rotation: tool.mark_rotation,
              vertices,
            })
          })
          .collect::<XrfResult<Vec<EditableWallmark>>>()?;

        Ok(EditableWallmarkSlot {
          shader: slot.shader.clone(),
          texture: slot.texture.clone(),
          marks,
        })
      })
      .collect::<XrfResult<Vec<EditableWallmarkSlot>>>()?;

    Ok(EditableWallmarkTool { slots, ..tool })
  }

  /// Exports the tool as `level.wallmarks`, as the editor has it once loaded: without decals of more than
  /// [`EditableWallmark::MAX_VERTICES`] (`LoadStream`), and then without empty slots (`RefiningSlots`).
  pub fn export(tool: &EditableWallmarkTool) -> LevelWallmarksFile {
    LevelWallmarksFile {
      slots: tool
        .slots
        .iter()
        .filter_map(|slot| {
          let marks: Vec<LevelWallmark> = slot
            .marks
            .iter()
            .filter(|mark| mark.vertices.len() <= EditableWallmark::MAX_VERTICES)
            .map(|mark| LevelWallmark {
              center: mark.bounds.center,
              radius: mark.bounds.radius,
              vertices: mark
                .vertices
                .iter()
                .map(|vertex| LevelWallmarkVertex {
                  position: vertex.position,
                  color: vertex.color,
                  u: vertex.u,
                  v: vertex.v,
                })
                .collect(),
            })
            .collect();

          (!marks.is_empty()).then(|| LevelWallmarkSlot {
            shader: slot.shader.clone(),
            texture: slot.texture.clone(),
            marks,
          })
        })
        .collect(),
    }
  }
}
