use xray_editable_level::EditableObjectTransform;
use xray_object_rawdata::ObjectDecompiler;
use xray_ogf::OgfFile;
use xray_spawn::{AlifeObject, AlifeObjectInherited};
use xrf_error::{XrfError, XrfResult};
use xrf_math::Vector3d;

use crate::geometry::level_decompiled_object::LevelDecompiledObject;

/// Converts a level's breakable parts back into the static objects they were cut from.
///
/// The Build exports each part (`ESceneObjectTool::ExportBreakableObjects`) as a rigid skeleton `meshes\brkbl#<N>.ogf`
/// in its box's frame, placed by a `breakable_object` at the box.
pub struct LevelBreakableConversion;

impl LevelBreakableConversion {
  /// Directory of the parts in the level's directory.
  pub const DIRECTORY: &'static str = "meshes";
  /// Start of a part's file name, before its number.
  const PREFIX: &'static str = "brkbl#";
  /// End of a part's file name.
  const EXTENSION: &'static str = ".ogf";

  /// Start of every part's path in the level's directory. The Build owns these files: the game would load stale ones
  /// left by a build of more parts.
  pub(crate) const FAMILY: &'static str = "meshes/brkbl#";

  /// Returns whether a file name in the parts' directory is an exported part's.
  pub fn is_part_file(name: &str) -> bool {
    name.starts_with(Self::PREFIX) && name.ends_with(Self::EXTENSION)
  }

  /// Returns whether a path in the level's directory is an exported part's, `meshes/brkbl#<N>.ogf`.
  pub fn is_part_path(path: &str) -> bool {
    path
      .split_once('/')
      .is_some_and(|(directory, name)| directory == Self::DIRECTORY && Self::is_part_file(name))
  }

  /// Returns the name of part `index`, `meshes\brkbl#<index>`, which its entity and visual take, and its path in the
  /// level's directory, `meshes/brkbl#<index>.ogf`.
  pub(crate) fn get_part_names(index: usize) -> (String, String) {
    (
      format!("{}\\{}{index}", Self::DIRECTORY, Self::PREFIX),
      format!("{}/{}{index}{}", Self::DIRECTORY, Self::PREFIX, Self::EXTENSION),
    )
  }

  /// Returns the path of the part a breakable's packet names, or `None` for another entity or one that names no part.
  ///
  /// The packet keeps the name lowercased and without its extension (`CSE_Visual::set_visual`).
  pub fn get_part_path(entity: &AlifeObject) -> Option<String> {
    let AlifeObjectInherited::CseAlifeObjectBreakable(breakable) = &entity.inherited else {
      return None;
    };
    let visual: &str = &breakable.base.visual_name;
    let visual: &str = visual.strip_suffix(Self::EXTENSION).unwrap_or(visual);
    let (directory, name) = visual.split_once('\\')?;

    (directory == Self::DIRECTORY && name.starts_with(Self::PREFIX))
      .then(|| format!("{directory}/{name}{}", Self::EXTENSION))
  }

  /// Decompiles a breakable's part into `levels\<level>\<level>_breakable_<index>`, placed as its packet was.
  ///
  /// # Errors
  ///
  /// Returns an error when the part is not a rigid skeleton or its geometry is inconsistent.
  pub fn decompile(
    name: &str,
    index: usize,
    entity: &AlifeObject,
    path: &str,
    part: &OgfFile,
  ) -> XrfResult<LevelDecompiledObject> {
    Ok(LevelDecompiledObject {
      reference: format!("levels\\{name}\\{name}_breakable_{index}"),
      transform: EditableObjectTransform {
        position: entity.header.position,
        // The engine applies the packet's angles with `setXYZ`, as a scene object's rotation is.
        rotation: entity.header.direction,
        scale: Vector3d::ONE,
      },
      source: path.to_owned(),
      decompile: ObjectDecompiler::decompile_breakable(part)?,
    })
  }

  /// Decompiles a part no breakable places into `levels\<level>\<level>_unplaced_breakable_<N>`, in its box's frame.
  ///
  /// An earlier Build leaves such parts behind, and the game never loads them.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is not a part's, the part is not a rigid skeleton, or its geometry is inconsistent.
  pub fn decompile_unplaced(name: &str, path: &str, part: &OgfFile) -> XrfResult<LevelDecompiledObject> {
    let number: &str = path
      .strip_prefix(Self::FAMILY)
      .and_then(|file| file.strip_suffix(Self::EXTENSION))
      .ok_or_else(|| XrfError::internal(format!("{path} is no breakable part's path")))?;

    Ok(LevelDecompiledObject {
      reference: format!("levels\\{name}\\{name}_unplaced_breakable_{number}"),
      transform: EditableObjectTransform::default(),
      source: path.to_owned(),
      decompile: ObjectDecompiler::decompile_breakable(part)?,
    })
  }
}
