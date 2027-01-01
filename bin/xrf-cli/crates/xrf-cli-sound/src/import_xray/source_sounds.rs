use std::path::{Path, PathBuf};

use xrf_cli_core::host_walk::HostWalk;
use xrf_collections::{BTreeMap, HashMap};
use xrf_error::{XrfError, XrfResult};
use xrf_extension::XrayExtension;
use xrf_fs::format_path;
use xrf_sound_definition::SoundPaths;
use xrf_sound_xray_import::XraySoundImport;

use crate::import_xray::sound_import_finding::SoundImportFinding;
use crate::import_xray::source_sound::SourceSound;

/// Every sound of an X-Ray tree.
pub(crate) struct SourceSounds {
  /// Sounds in the order of their names.
  pub(crate) sounds: Vec<SourceSound>,
  /// Files that are no sound to import, and directories that did not read.
  pub(crate) findings: Vec<SoundImportFinding>,
}

impl SourceSounds {
  /// Finds the sounds of `input`, a game data tree or its `sounds` directory.
  ///
  /// # Errors
  ///
  /// Returns an error when `input` cannot be listed, or has no `sounds`.
  pub(crate) fn find(input: &Path) -> XrfResult<Self> {
    let directory: PathBuf = Self::find_directory(input)?;
    let mut sounds: BTreeMap<String, SourceSound> = BTreeMap::new();
    let mut thumbnails: HashMap<String, PathBuf> = HashMap::default();
    let mut findings: Vec<SoundImportFinding> = Vec::new();

    for file in HostWalk::files_matching(&directory, |it| Self::find_extension(it).is_some()) {
      let file: PathBuf = match file {
        Ok(file) => file,
        Err(error) => {
          findings.push(SoundImportFinding::new(&directory, error.to_string()));

          continue;
        }
      };
      let Some(extension) = Self::find_extension(&file) else {
        continue;
      };
      let path: &Path = file.strip_prefix(&directory).unwrap_or(&file);

      if path.to_str().is_none() {
        findings.push(SoundImportFinding::new(&file, String::from("Its path is not UTF-8")));

        continue;
      }

      let name: String = match XraySoundImport::name_sound(&xrf_fs::format_portable_path(path)) {
        Ok(name) => name,
        Err(error) => {
          findings.push(SoundImportFinding::new(&file, error.to_string()));

          continue;
        }
      };

      if extension == XrayExtension::Thm {
        thumbnails.insert(name, file);
      } else if let Some(earlier) = sounds.get(&name) {
        findings.push(SoundImportFinding::new(
          &file,
          format!(
            "It is the same sound as {}: remove one of the two",
            format_path(&earlier.file)
          ),
        ));
      } else {
        sounds.insert(
          name.clone(),
          SourceSound {
            name,
            file,
            extension,
            thumbnail: None,
          },
        );
      }
    }

    Ok(Self {
      sounds: sounds
        .into_values()
        .map(|it| SourceSound {
          thumbnail: thumbnails.remove(&it.name),
          ..it
        })
        .collect(),
      findings,
    })
  }

  /// Returns the extension of `file` when it is one of a sound or its thumbnail.
  fn find_extension(file: &Path) -> Option<XrayExtension> {
    [XrayExtension::Ogg, XrayExtension::Wav, XrayExtension::Thm]
      .into_iter()
      .find(|it| it.matches_path(file))
  }

  /// Returns `input` when it is a `sounds` directory, else the one in it, in any case.
  fn find_directory(input: &Path) -> XrfResult<PathBuf> {
    let is_sounds = |path: &Path| {
      path.is_dir()
        && path
          .file_name()
          .is_some_and(|it| it.eq_ignore_ascii_case(SoundPaths::DIRECTORY))
    };

    if is_sounds(input) {
      return Ok(input.to_path_buf());
    }

    // A relative path may not show the name of its directory.
    let absolute: PathBuf = xrf_fs::resolve_absolute_path(input)?;

    if is_sounds(&absolute) {
      return Ok(absolute);
    }

    for entry in xrf_fs::read_dir(input)
      .map_err(|error| XrfError::io(format!("{} was not read: {error}", format_path(input)), error.kind()))?
    {
      let path: PathBuf = entry?.path();

      if is_sounds(&path) {
        return Ok(path);
      }
    }

    // The rules of a part would stand in for those of the whole.
    Err(XrfError::not_found(format!(
      "{} has no 'sounds' directory: sounds are imported all at once",
      format_path(input)
    )))
  }
}
