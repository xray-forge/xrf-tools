use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_gltf::GltfFile;
use xrf_model_definition::{ClipSetSource, ModelDefinitions, RigDefinition, RigMask};
use xrf_model_gltf_import::{GltfClipImport, GltfModelSource};
use xrf_skeleton::{ClipSet, Skeleton};
use xrf_vfs::{XrayLogicalPath, XraySearch};
use xrf_visual::{AnimatedSkeleton, AnimationLibrary};

use crate::report::LevelReport;
use crate::visuals::SpawnVisuals;
use crate::visuals::authored_file::AuthoredFile;
use crate::visuals::clip_library_key::ClipLibraryKey;

/// Clips that authored models play, each set of them read once for all.
pub(crate) struct AuthoredClips<'a> {
  pub(crate) search: &'a XraySearch,
  pub(crate) definitions: &'a ModelDefinitions,
  pub(crate) visuals: &'a SpawnVisuals,
}

impl<'a> AuthoredClips<'a> {
  /// Finds the rig that the definition of `authored` names.
  pub(crate) fn find_rig(&self, authored: &AuthoredFile) -> Option<&'a RigDefinition> {
    self.definitions.get_rig(authored.rig.as_deref()?)
  }

  /// Creates the skeleton that plays the clips of `authored`, whose glTF file is `file` and has the bones of
  /// `skeleton`: those of the clip sets it names, in their order. The clips in its own file come first when none of the
  /// sets is of that file. A set of another file that does not read is logged and left out.
  ///
  /// # Errors
  ///
  /// Returns an error when a clip in its own file is refused.
  pub(crate) fn animate(
    &self,
    authored: &AuthoredFile,
    file: GltfFile,
    skeleton: Skeleton,
  ) -> XrfResult<AnimatedSkeleton> {
    let mut libraries: Vec<Arc<AnimationLibrary>> = Vec::new();

    if !skeleton.bones.is_empty() {
      let own: ClipSetSource = ClipSetSource::undescribed(&authored.path);
      let sets: Vec<&ClipSetSource> = self.definitions.list_clip_sets(&authored.clip_sets);
      let masks: &[RigMask] = self
        .find_rig(authored)
        .map(|it| it.masks.as_slice())
        .unwrap_or_default();
      let mut file: Option<GltfFile> = Some(file);

      if !sets.iter().any(|it| Self::is_of_file(it, authored)) {
        libraries.extend(self.read(&own, &[], file.take())?);
      }

      for set in sets {
        if Self::is_of_file(set, authored) {
          libraries.extend(self.read(set, masks, file.take())?);
        } else {
          libraries.extend(self.read(set, masks, None).ok().flatten());
        }
      }
    }

    Ok(AnimatedSkeleton::new(skeleton, libraries))
  }

  fn is_of_file(set: &ClipSetSource, authored: &AuthoredFile) -> bool {
    XrayLogicalPath::new(&set.path).is_ok_and(|path| XrayLogicalPath::new(&authored.path).is_ok_and(|own| own == path))
  }

  /// Reads the clips of `set` on first request, from `file` when the caller has it. It is `None` when there is no clip,
  /// since a library keeps the whole file in memory.
  fn read(
    &self,
    set: &ClipSetSource,
    masks: &[RigMask],
    file: Option<GltfFile>,
  ) -> XrfResult<Option<Arc<AnimationLibrary>>> {
    let key: ClipLibraryKey = ClipLibraryKey {
      path: set.path.clone(),
      clip_set: set.name.clone(),
      masks: masks.to_vec(),
    };

    let is_shared: bool = file.is_none();

    self.visuals.libraries.get_or_read(key, || {
      file
        .map_or_else(|| GltfModelSource::new(self.search, &set.path)?.read(), Ok)
        .and_then(|file| GltfClipImport::read(file, set, masks))
        .map(|clips: ClipSet| (!clips.clips.is_empty()).then(|| Arc::new(AnimationLibrary::new(clips))))
        .inspect_err(|error| {
          // The model of its own file is refused whole, and reported so.
          if is_shared {
            LevelReport::refused_clip_set(set, error);
          }
        })
    })
  }
}
