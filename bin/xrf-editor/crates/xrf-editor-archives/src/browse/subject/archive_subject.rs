use std::path::Path;

use serde::Serialize;
use xrf_archive::{ARCHIVE_READ_POLICY, ArchiveProject, ArchiveReadResult};
use xrf_archive_pack::{
  ArchiveExtractDirectoryResult, ArchiveExtractOptions, ArchiveExtractResult, ArchiveUnpacker, XrayWorldExtractor,
};
use xrf_archive_stats::ArchiveStatistics;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, AssetTextureDescriptor};
use xrf_editor_core::session::{SessionDerived, SessionSnapshot};
use xrf_vfs::{XrayArchiveSource, XrayInputRecord, XrayMountMode, XrayRoots, XraySearch};

use crate::browse::report::{ArchiveOverrideReport, ArchiveResolution};
use crate::browse::subject::{ArchiveNameIndex, ArchiveProjectView, ArchiveWorld, ArchiveWorldEntry};
use crate::describe::{ArchiveDescribeSource, ArchiveFileDescription};

/// Subject open in the explorer: a set of volumes, or a whole mounted world.
///
/// Each variant keeps the roots it reads through, so a reader that needs a whole search, such as the visuals viewer,
/// can mount the same arrangement for either kind.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ArchiveSubject {
  /// Volumes at one path, merged into a single name table.
  Volumes {
    #[serde(serialize_with = "ArchiveProjectView::serialize_project")]
    #[cfg_attr(feature = "typescript-bindings", specta(type = ArchiveProjectView<'static>))]
    project: ArchiveProject,
    /// Every volume under the project's root.
    roots: XrayRoots,
    /// Index of the name table, for references spelled differently from the volume.
    #[serde(skip)]
    #[cfg_attr(feature = "typescript-bindings", specta(skip))]
    names: ArchiveNameIndex,
  },
  /// Game directory read as the engine mounts it, with its archives and loose files together.
  World {
    world: ArchiveWorld,
    /// Roots the world was opened over, used to list it again after a commit.
    roots: XrayRoots,
  },
}

impl ArchiveSubject {
  /// Creates the subject of the volume set `project`. Its name table is indexed on first need.
  pub fn of_volumes(project: ArchiveProject) -> Self {
    // todo: Serve a volume set's search from the volumes this subject already read, so the first model preview does not
    //  index the set's name tables a second time in the asset mounts.
    Self::Volumes {
      roots: XrayRoots::one(project.get_root().to_path_buf(), XrayMountMode::Volumes),
      project,
      names: ArchiveNameIndex::default(),
    }
  }

  /// Lists the world `search` reaches over `roots`, recording what the listing read, so that a commit to any of it
  /// lists the world again.
  pub fn read_world(search: XraySearch, roots: XrayRoots) -> SessionDerived<Self> {
    let inputs: XrayInputRecord = XrayInputRecord::new();
    let world: ArchiveWorld = ArchiveWorld::list(&search.clone().with_recording(&inputs), search);

    SessionDerived::new(Self::World { world, roots }, inputs)
  }

  /// Lists the open world again over its roots, after a commit changed what its listing read.
  ///
  /// A volume set records nothing it read, so no commit moves it.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be searched, or for a volume set.
  pub fn derive(current: &SessionSnapshot<Self>, assets: &AssetMountState) -> TauriResult<SessionDerived<Self>> {
    match &**current {
      Self::World { roots, .. } => Ok(Self::read_world(assets.search(roots)?, roots.clone())),
      Self::Volumes { .. } => Err(String::from("An archive volume set does not follow commits")),
    }
  }

  /// Returns the source a describer reads this subject through.
  pub fn to_describe_source(&self) -> ArchiveDescribeSource<'_> {
    match self {
      Self::Volumes { project, names, .. } => ArchiveDescribeSource::Volumes { project, names },
      Self::World { world, .. } => ArchiveDescribeSource::World { world },
    }
  }

  /// Returns the open volume set.
  ///
  /// # Errors
  ///
  /// Returns an error when a world is open instead.
  pub fn require_volumes(&self) -> TauriResult<&ArchiveProject> {
    match self {
      Self::Volumes { project, .. } => Ok(project),
      Self::World { .. } => Err(String::from(
        "This command needs an archive volume set open, not a game folder",
      )),
    }
  }

  /// Breaks down the files of this subject by extension, directory, size and source.
  pub fn describe_statistics(&self) -> ArchiveStatistics {
    match self {
      Self::Volumes { project, .. } => ArchiveStatistics::of_volumes(project),
      Self::World { world, .. } => ArchiveStatistics::of_world(&world.files, &world.mounts, &world.sources),
    }
  }

  /// Lists the overridden and unreachable copies of this subject's engine paths.
  pub fn describe_overrides(&self) -> ArchiveOverrideReport {
    match self {
      Self::Volumes { project, .. } => {
        let (overridden, unreachable) = XrayArchiveSource::describe_overrides_of(project);

        ArchiveOverrideReport {
          overridden: overridden.into_iter().map(ArchiveWorldEntry::from).collect(),
          unreachable,
        }
      }
      Self::World { world, .. } => ArchiveOverrideReport {
        overridden: world
          .files
          .iter()
          .filter(|entry| !entry.shadowed.is_empty())
          .cloned()
          .collect(),
        unreachable: world.collisions.clone(),
      },
    }
  }

  /// Lists the sources this subject searches, in search order.
  pub fn describe_resolution(&self) -> ArchiveResolution {
    match self {
      Self::Volumes { project, .. } => ArchiveResolution::of_volumes(project),
      Self::World { world, .. } => ArchiveResolution::of_search(&world.search),
    }
  }

  /// Reads one file as text, when the viewers' read policy allows it.
  ///
  /// Every read of a subject accepts an engine path in any spelling, for a volume set and a world alike.
  ///
  /// # Errors
  ///
  /// Returns an error when the subject has no such file, the policy refuses it, or its bytes cannot be read or decoded.
  pub fn read_text(&self, name: &str) -> TauriResult<ArchiveReadResult> {
    match self {
      Self::Volumes { project, names, .. } => {
        project.read_file_as_string(names.resolve(project, name), &ARCHIVE_READ_POLICY)
      }
      Self::World { world, .. } => world.read_text(name, &ARCHIVE_READ_POLICY),
    }
    .map_err(|error| format!("Failed to read '{name}': {error}"))
  }

  /// Returns the unpacked bytes of one file.
  ///
  /// # Errors
  ///
  /// Returns an error when the subject has no such file, or its bytes cannot be read.
  pub fn read_bytes(&self, name: &str) -> TauriResult<Vec<u8>> {
    self
      .to_describe_source()
      .read_bytes(name)
      .map_err(|error| format!("Failed to read '{name}': {error}"))
  }

  /// Describes one file as text, for a format the viewer cannot draw. A format without a describer is not an error.
  ///
  /// # Errors
  ///
  /// Returns an error when the subject has no such file, or its describer cannot read it.
  pub fn describe_file(&self, name: &str) -> TauriResult<ArchiveFileDescription> {
    ArchiveFileDescription::of(&self.to_describe_source(), name, &ARCHIVE_READ_POLICY)
      .map_err(|error| format!("Failed to describe '{name}': {error}"))
  }

  /// Describes one texture without decoding it into a picture.
  ///
  /// # Errors
  ///
  /// Returns an error when the subject has no such file, or its bytes cannot be read.
  pub fn describe_texture(&self, name: &str) -> TauriResult<AssetTextureDescriptor> {
    self
      .to_describe_source()
      .describe_texture(name)
      .map_err(|error| format!("Failed to describe texture '{name}': {error}"))
  }

  /// Writes one file to `destination`.
  ///
  /// # Errors
  ///
  /// Returns an error when the subject has no such file, or its bytes cannot be read or written.
  pub fn extract_file(&self, name: &str, destination: &Path) -> TauriResult<ArchiveExtractResult> {
    match self {
      Self::Volumes { project, names, .. } => {
        ArchiveUnpacker::extract_file(project, names.resolve(project, name), destination)
      }
      Self::World { world, .. } => XrayWorldExtractor::extract_file(&world.search, name, destination),
    }
    .map_err(String::from)
  }

  /// Writes everything under one directory into `destination`, as `options` say. An empty prefix extracts the whole
  /// tree.
  ///
  /// # Errors
  ///
  /// Returns an error when nothing lies under the prefix, or an entry cannot be read or written.
  pub fn extract_directory(
    &self,
    prefix: &str,
    destination: &Path,
    options: ArchiveExtractOptions,
  ) -> TauriResult<ArchiveExtractDirectoryResult> {
    match self {
      Self::Volumes { project, .. } => ArchiveUnpacker::extract_directory_opt(project, prefix, destination, options),
      Self::World { world, .. } => {
        XrayWorldExtractor::extract_directory_opt(&world.search, prefix, destination, options)
      }
    }
    .map_err(String::from)
  }
}
