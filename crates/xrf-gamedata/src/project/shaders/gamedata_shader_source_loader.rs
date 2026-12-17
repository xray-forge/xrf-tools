use std::cell::RefCell;
use std::path::{Path, PathBuf};

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::{XrayExtension, XrayExtensionOf};
use xrf_fs::format_path;
use xrf_job::JobHandle;
use xrf_shaders::XrayShaderSourceLoader;
use xrf_vfs::XraySearch;

/// Loads shader sources through mounted sources, so an installation's `db\shaders` volume reads like a loose tree.
///
/// A header is read once and held for as long as the loader lives, since hundreds of shaders include the same few. Any
/// other source is read each time it is asked for: most are loaded once, as the shader being checked.
pub(crate) struct GamedataShaderSourceLoader<'a> {
  /// Every header asked for so far, `None` for one no mount holds: a shader names a header by the first of several
  /// paths it may be at, so the same absent path is asked for as often as the header is included.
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

  /// The bytes of a source as the mounts hold it, `None` where none does.
  fn read_source(&self, logical_path: &str) -> XrfResult<Option<Vec<u8>>> {
    // Absence is not an error here: a missing include is reported by the caller as a finding against the shader that
    // names it, which is more useful than a read failure with no context.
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

  use xrf_error::XrfResult;
  use xrf_job::JobHandle;
  use xrf_shaders::XrayShaderSourceLoader;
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
