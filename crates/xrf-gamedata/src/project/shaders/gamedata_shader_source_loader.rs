use std::cell::RefCell;
use std::path::{Path, PathBuf};

use xray_shaders::XrayShaderSourceLoader;
use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::{XrayExtension, XrayExtensionOf};
use xrf_fs::format_path;
use xrf_job::JobHandle;
use xrf_vfs::XraySearch;

/// Loads shader sources through the mounts, so an installation's `db\shaders` volume reads like a loose tree.
///
/// Headers are kept for the life of the loader, since hundreds of shaders include the same few. Any other source is
/// read on each request, as most are loaded once.
pub(crate) struct GamedataShaderSourceLoader<'a> {
  /// Headers requested so far, `None` for one that no mount has. A shader tries several paths for a header, so the same
  /// absent path is requested often.
  headers: RefCell<HashMap<PathBuf, Option<Vec<u8>>>>,
  job: JobHandle,
  search: &'a XraySearch,
}

impl<'a> GamedataShaderSourceLoader<'a> {
  pub(crate) fn new(search: &'a XraySearch) -> Self {
    Self {
      headers: RefCell::default(),
      search,
      job: JobHandle::inert(),
    }
  }

  pub(crate) fn with_job(mut self, job: JobHandle) -> Self {
    self.job = job;
    self
  }

  /// Reads the bytes of a source, or returns `None` when no mount has it.
  fn read_source(&self, logical_path: &str) -> XrfResult<Option<Vec<u8>>> {
    // Not an error: the caller reports a missing include as a finding against the shader naming it.
    let Some(asset) = self.search.find(logical_path)? else {
      return Ok(None);
    };

    self.search.read_asset(&asset).map(Some)
  }
}

impl XrayShaderSourceLoader for GamedataShaderSourceLoader<'_> {
  fn load_source(&self, path: &Path) -> XrfResult<Option<Vec<u8>>> {
    self.job.check_cancelled()?;

    if let Some(header) = self.headers.borrow().get(path) {
      return Ok(header.clone());
    }

    let logical_path: &str = path.to_str().ok_or_else(|| {
      XrfError::invalid(format!(
        "Shader source path is not valid unicode: {}",
        format_path(path)
      ))
    })?;
    let source: Option<Vec<u8>> = self.read_source(logical_path)?;

    if XrayExtensionOf::of(logical_path).known() == Some(XrayExtension::H) {
      self.headers.borrow_mut().insert(path.to_path_buf(), source.clone());
    }

    Ok(source)
  }
}

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use xray_shaders::XrayShaderSourceLoader;
  use xrf_error::XrfResult;
  use xrf_job::JobHandle;
  use xrf_testing::GeneratedResources;
  use xrf_vfs::{XrayLookupScope, XraySearch, XrayVfs};

  use super::GamedataShaderSourceLoader;

  fn mount(root: &Path) -> XrfResult<XraySearch> {
    let mut vfs: XrayVfs = XrayVfs::new();

    vfs.mount_directory("", root)?;

    Ok(XraySearch::new(vfs).with_search_path("gamedata", XrayLookupScope::all()))
  }

  #[test]
  fn a_header_is_read_once_for_each_loader_and_any_other_source_every_time() -> XrfResult {
    let root: PathBuf = GeneratedResources::create_dir("shaders/loader-headers")?;

    xrf_fs::write(root.join("common.h"), "old")?;
    xrf_fs::write(root.join("main.ps"), "old")?;

    let search: XraySearch = mount(&root)?;
    let loader: GamedataShaderSourceLoader<'_> = GamedataShaderSourceLoader::new(&search);

    assert_eq!(loader.load_source(Path::new("common.h"))?, Some(b"old".to_vec()));
    assert_eq!(loader.load_source(Path::new("main.ps"))?, Some(b"old".to_vec()));
    assert_eq!(loader.load_source(Path::new("absent.h"))?, None);

    xrf_fs::write(root.join("common.h"), "new")?;
    xrf_fs::write(root.join("main.ps"), "new")?;

    assert_eq!(loader.load_source(Path::new("common.h"))?, Some(b"old".to_vec()));
    assert_eq!(loader.load_source(Path::new("main.ps"))?, Some(b"new".to_vec()));
    assert_eq!(loader.load_source(Path::new("absent.h"))?, None);
    assert_eq!(
      GamedataShaderSourceLoader::new(&search).load_source(Path::new("common.h"))?,
      Some(b"new".to_vec())
    );

    xrf_fs::remove_dir_all(root)?;

    Ok(())
  }

  #[test]
  fn a_cancelled_job_stops_a_header_already_held() -> XrfResult {
    let root: PathBuf = GeneratedResources::create_dir("shaders/loader-cancelled")?;

    xrf_fs::write(root.join("common.h"), "float value;")?;

    let search: XraySearch = mount(&root)?;
    let job: JobHandle = JobHandle::inert();
    let loader: GamedataShaderSourceLoader<'_> = GamedataShaderSourceLoader::new(&search).with_job(job.clone());

    loader.load_source(Path::new("common.h"))?;
    job.cancel();

    assert!(loader.load_source(Path::new("common.h")).is_err());

    xrf_fs::remove_dir_all(root)?;

    Ok(())
  }
}
