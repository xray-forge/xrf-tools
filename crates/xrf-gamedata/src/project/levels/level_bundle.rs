use xrf_job::JobHandle;
use xrf_vfs::XrayAssetType;

use crate::project::gamedata_project::GamedataProject;
use crate::project::levels::level_engine_constants::LEVELS_DIRECTORY;

/// Level bundle directory, addressed as the engine addresses `$level$`.
pub(crate) struct LevelBundle<'a> {
  job: &'a JobHandle,
  project: &'a GamedataProject,
  name: &'a str,
}

impl<'a> LevelBundle<'a> {
  pub(crate) fn new(project: &'a GamedataProject, name: &'a str, job: &'a JobHandle) -> Self {
    Self { job, project, name }
  }

  pub(crate) fn job(&self) -> &JobHandle {
    self.job
  }

  pub(crate) fn name(&self) -> &str {
    self.name
  }

  pub(crate) fn project(&self) -> &'a GamedataProject {
    self.project
  }

  /// Returns the logical path of the bundle directory, used as a finding subject.
  pub(crate) fn path(&self) -> String {
    Self::path_of(self.name)
  }

  /// Returns the logical path of a file inside the bundle, used as a finding subject.
  pub(crate) fn file_path(&self, file: &str) -> String {
    format!("{LEVELS_DIRECTORY}\\{}\\{file}", self.name)
  }

  /// Returns the logical path of a bundle directory, which need not exist.
  pub(crate) fn path_of(name: &str) -> String {
    format!("{LEVELS_DIRECTORY}\\{name}")
  }

  /// Returns the logical path of a bundle file that the project has, loose or archived.
  pub(crate) fn resolved_file(&self, file: &str) -> Option<String> {
    let logical: String = self.file_path(file);

    self.project.find(&logical).ok().flatten().map(|_| logical)
  }

  /// Returns the size of a bundle file without reading it, so a truncated file is caught before parsing.
  pub(crate) fn file_size(&self, file: &str) -> Option<u64> {
    self.project.size(&self.file_path(file))
  }

  pub(crate) fn contains(&self, file: &str) -> bool {
    self.file_size(file).is_some()
  }

  /// Returns whether a texture reference resolves as in the renderer.
  ///
  /// `CRender::texture_load` tries `$level$` before `$game_textures$`, so lightmaps and terrain atlases inside the
  /// bundle resolve too. It tries `$game_saves$` in between, which is not part of gamedata.
  pub(crate) fn resolves_texture(&self, reference: &str) -> bool {
    let logical: String = XrayAssetType::Dds
      .get_rules()
      .expect("dds has rules")
      .to_logical_path(reference);

    let in_bundle: bool = self
      .project
      .find(&format!("{}\\{logical}", self.path()))
      .ok()
      .flatten()
      .is_some();

    in_bundle || self.project.dds_texture(reference).ok().flatten().is_some()
  }
}
