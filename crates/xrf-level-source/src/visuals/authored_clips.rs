use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_gltf::GltfFile;
use xrf_job::parallel::current_thread_index;
use xrf_job::parallel::prelude::*;
use xrf_model_definition::{ClipSetSource, ModelDefinitions, RigDefinition, RigMask};
use xrf_model_gltf_import::{GltfClipImport, GltfModelSource};
use xrf_skeleton::{ClipSet, Skeleton};
use xrf_vfs::{XrayLogicalPath, XraySearch};
use xrf_visual::{AnimatedSkeleton, AnimationLibrary};

use crate::report::LevelReport;
use crate::visuals::SpawnVisuals;
use crate::visuals::authored_file::AuthoredFile;
use crate::visuals::clip_library_key::ClipLibraryKey;
use crate::visuals::clip_set_read::ClipSetRead;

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

  /// Reads the clip sets that `authored` plays from other files in parallel on the caller's pool, so that a later read
  /// of the model finds them. Outside any pool it does nothing, since that read takes as long. The glTF file is not
  /// read yet, so the sets that the definition of a model without bones names are read for nothing.
  pub(crate) fn read_ahead(&self, authored: &AuthoredFile) {
    if current_thread_index().is_none() {
      return;
    }

    let masks: &[RigMask] = self.get_masks(authored);

    self
      .definitions
      .list_clip_sets(&authored.clip_sets)
      .into_par_iter()
      .filter(|it| !Self::is_of_file(it, authored))
      .for_each(|set| {
        // One that does not read is logged, and left out when the model is read.
        let _ = self.read(ClipSetRead {
          set,
          masks,
          is_own: false,
          file: None,
        });
      });
  }

  /// Creates the skeleton that plays the clips of `authored`, whose glTF file is `file` and has the bones of
  /// `skeleton`: those of the clip sets it names, in their order. The clips in its own file come first when none of the
  /// sets is of that file. A set of another file that does not read is logged and left out.
  ///
  /// The sets are read in parallel on the caller's pool, as a stalker's are in about a hundred files. The pool that a
  /// visual is read on has one thread, so [`Self::read_ahead`] reads its sets before. Outside any pool no plan limits
  /// the read, so it takes the calling thread alone. Every set is read even when one is refused, so all that do not
  /// read are logged.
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
    if skeleton.bones.is_empty() {
      return Ok(AnimatedSkeleton::new(skeleton, Vec::new()));
    }

    let own: ClipSetSource = ClipSetSource::undescribed(&authored.path);
    let sets: Vec<&ClipSetSource> = self.definitions.list_clip_sets(&authored.clip_sets);
    let masks: &[RigMask] = self.get_masks(authored);
    let mut file: Option<GltfFile> = Some(file);
    let mut reads: Vec<ClipSetRead<'_>> = Vec::with_capacity(sets.len() + 1);

    if !sets.iter().any(|it| Self::is_of_file(it, authored)) {
      reads.push(ClipSetRead {
        set: &own,
        masks: &[],
        is_own: true,
        file: file.take(),
      });
    }

    for set in sets {
      let is_own: bool = Self::is_of_file(set, authored);

      reads.push(ClipSetRead {
        set,
        masks,
        is_own,
        file: if is_own { file.take() } else { None },
      });
    }

    let read: Vec<XrfResult<Option<Arc<AnimationLibrary>>>> = if current_thread_index().is_some() {
      reads.into_par_iter().map(|it| self.read(it)).collect()
    } else {
      reads.into_iter().map(|it| self.read(it)).collect()
    };
    // Collected in order, so that of several errors the first is always the one returned.
    let libraries: Vec<Option<Arc<AnimationLibrary>>> = read.into_iter().collect::<XrfResult<_>>()?;

    Ok(AnimatedSkeleton::new(
      skeleton,
      libraries.into_iter().flatten().collect(),
    ))
  }

  /// Returns the masks of the rig of `authored`, none for a model without one.
  fn get_masks(&self, authored: &AuthoredFile) -> &'a [RigMask] {
    self
      .find_rig(authored)
      .map(|it| it.masks.as_slice())
      .unwrap_or_default()
  }

  fn is_of_file(set: &ClipSetSource, authored: &AuthoredFile) -> bool {
    XrayLogicalPath::new(&set.path).is_ok_and(|path| XrayLogicalPath::new(&authored.path).is_ok_and(|own| own == path))
  }

  /// Reads the clips of a set on first request. It is `None` when there is no clip, since a library keeps the whole file
  /// in memory, and for a set of another file that does not read.
  ///
  /// # Errors
  ///
  /// Returns an error when a clip in the model's own file is refused.
  fn read(&self, read: ClipSetRead<'_>) -> XrfResult<Option<Arc<AnimationLibrary>>> {
    let ClipSetRead {
      set,
      masks,
      is_own,
      file,
    } = read;
    let key: ClipLibraryKey = ClipLibraryKey {
      path: set.path.clone(),
      clip_set: set.name.clone(),
      masks: masks.to_vec(),
    };

    let library: XrfResult<Option<Arc<AnimationLibrary>>> = self.visuals.libraries.get_or_read(key, || {
      file
        .map_or_else(|| GltfModelSource::new(self.search, &set.path)?.read(), Ok)
        .and_then(|file| GltfClipImport::read(file, set, masks))
        .map(|clips: ClipSet| (!clips.clips.is_empty()).then(|| Arc::new(AnimationLibrary::new(clips))))
        .inspect_err(|error| {
          // The model of its own file is refused whole, and reported so.
          if !is_own {
            LevelReport::refused_clip_set(set, error);
          }
        })
    });

    if is_own { library } else { Ok(library.ok().flatten()) }
  }
}
