use std::path::{Path, PathBuf};

use xrf_cli_core::arguments::FurtherRootsArgument;
use xrf_cli_core::host_walk::HostWalk;
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_gltf::GltfFormat;
use xrf_model_xray_import::{ModelImportFinding, ModelImportReport, ModelSourceFile, ModelTreeImport};
use xrf_vfs::XrayRootProbe;

/// Import of the X-Ray models and motion banks below a path of the host.
pub(crate) struct HostModelImport<'a> {
  /// Root of the tree written to.
  pub(crate) destination: &'a Path,
  /// Roots searched for textures, motion banks and skeletons after the models' own tree.
  pub(crate) roots: &'a [PathBuf],
  /// Form of the written models and clips.
  pub(crate) format: GltfFormat,
  /// Whether files already at the destination are replaced.
  pub(crate) is_forced: bool,
}

impl HostModelImport<'_> {
  /// Imports the model or the motion bank at `source`, or every one below it, with their textures.
  ///
  /// # Errors
  ///
  /// Returns an error, with no file written, when there is none, they are of several trees, a root cannot be searched,
  /// or [`ModelTreeImport::stage`] refuses them; and when a file cannot be replaced or removed.
  pub(crate) fn import(&self, source: &Path) -> XrfResult<ModelImportReport> {
    let mut findings: Vec<ModelImportFinding> = Vec::new();
    let mut files: Vec<PathBuf> = Vec::new();

    for file in HostWalk::files_with(source, XrayExtension::Ogf) {
      match file {
        Ok(file) => files.push(file),
        // Nothing else is there to import when the source itself cannot be read.
        Err(error) if !source.exists() => return Err(error),
        Err(error) => findings.push(ModelImportFinding::new(
          xrf_fs::format_portable_path(source),
          error.to_string(),
        )),
      }
    }

    // A source that is a file was found above, whatever its extension is, and so was a directory that does not read.
    if source.is_dir() {
      files.extend(
        HostWalk::files_with(source, XrayExtension::Omf)
          .into_iter()
          .filter_map(Result::ok),
      );
    }

    let Some(first) = files.first() else {
      return Err(XrfError::not_found(format!(
        "No OGF models or OMF motion banks under {}",
        format_path(source)
      )));
    };

    // Absolute, since the tree may be above what a relative path shows.
    let tree: Option<PathBuf> = XrayRootProbe::implied_root(xrf_fs::resolve_absolute_path(first)?);
    let mut report: ModelImportReport = ModelTreeImport {
      destination: self.destination,
      search: FurtherRootsArgument::open_search(tree.as_deref(), self.roots)?,
      format: self.format,
      is_forced: self.is_forced,
      is_copying_textures: true,
    }
    .stage(Self::place_files(files, source, tree.as_deref())?)?
    .publish()?;

    report.findings.splice(0..0, findings);

    Ok(report)
  }

  /// Finds the place of each of `files` in `tree`, or below X-Ray's `meshes` as it is below `source` when it sits in
  /// none.
  ///
  /// # Errors
  ///
  /// Returns an error when a file is outside `tree`.
  fn place_files(files: Vec<PathBuf>, source: &Path, tree: Option<&Path>) -> XrfResult<Vec<ModelSourceFile>> {
    let source: PathBuf = xrf_fs::resolve_absolute_path(source)?;
    // A source that is a file has its name alone below it.
    let base: &Path = match tree {
      Some(tree) => tree,
      None if source.is_file() => source.parent().unwrap_or(&source),
      None => &source,
    };

    files
      .into_iter()
      .map(|file| {
        let absolute: PathBuf = xrf_fs::resolve_absolute_path(&file)?;
        let place: &Path = absolute.strip_prefix(base).map_err(|_| {
          XrfError::invalid(format!(
            "{} is not in {}: import one game data tree at a time",
            format_path(&file),
            format_path(base)
          ))
        })?;
        let place: String = xrf_fs::format_portable_path(place);

        Ok(ModelSourceFile::Host {
          file,
          place: match tree {
            Some(_) => place,
            None => format!("meshes/{place}"),
          },
        })
      })
      .collect()
  }
}
