use std::collections::BTreeSet;

use xrf_editable_object::EditableObjectFile;
use xrf_level::BuildPrjFile;

use crate::trees::level_lod_strip::LevelLodStrip;

/// The library objects and textures a build's files come from, beside the scene and the game's libraries, so a caller
/// knows what a change of makes them stale.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevelBuildInputs {
  /// Each object by its reference, its path below the objects root without the extension.
  pub objects: BTreeSet<String>,
  /// Each texture the project names or an object draws with, by its name below the textures root without the extension,
  /// and the impostor strips an object may have. One the textures root lacks was not read.
  pub textures: BTreeSet<String>,
}

impl LevelBuildInputs {
  /// What a build of `project` read, `objects` the library objects it placed.
  pub(crate) fn of<'a>(
    project: &BuildPrjFile,
    objects: impl IntoIterator<Item = (&'a str, &'a EditableObjectFile)>,
  ) -> Self {
    let mut inputs: Self = Self {
      objects: BTreeSet::new(),
      textures: project
        .textures
        .iter()
        .map(|texture| texture.name.value.clone())
        .collect(),
    };

    for (reference, object) in objects {
      inputs.objects.insert(reference.to_owned());
      inputs
        .textures
        .extend(object.surfaces.iter().flatten().map(|surface| surface.texture.clone()));

      if object.flags & EditableObjectFile::USING_LOD_FLAG != 0 {
        let strip: String = LevelLodStrip::get_texture_name(reference);

        inputs
          .textures
          .insert(format!("{strip}{}", LevelLodStrip::NORMAL_SUFFIX));
        inputs.textures.insert(strip);
      }
    }

    inputs
  }
}
