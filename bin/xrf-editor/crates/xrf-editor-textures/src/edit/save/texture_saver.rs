use std::path::{Path, PathBuf};

use xray_thm::{ThmFile, ThmFormat};
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, FileStamp};
use xrf_job::{JobHandle, JobOutcome};

use crate::edit::{TextureDescriptorSave, TextureSaveOutcome, TextureStagedWriter, TextureWrite};

/// File built by the save but not yet published, with the stamp it was read under.
struct PreparedFile {
  path: PathBuf,
  bytes: Vec<u8>,
  expected: Option<FileStamp>,
}

/// Publishes the edited descriptor and, when its content changed, the texture.
pub(crate) struct TextureSaver;

impl TextureSaver {
  /// Writes a descriptor and, when given, its texture in one commit.
  ///
  /// Both files are staged first. The commit is all or nothing for files in a writable mount. The descriptor takes the
  /// format of a written texture when it can name it.
  ///
  /// # Errors
  ///
  /// Returns an error when a target changed since it was read, or a file cannot be built, staged or published.
  pub(crate) fn save(
    assets: &AssetMountState,
    job: &JobHandle,
    descriptor: &TextureDescriptorSave,
    texture: Option<TextureWrite>,
  ) -> TauriResult<TextureSaveOutcome> {
    let mut prepared: Vec<PreparedFile> = Vec::with_capacity(2);
    let mut synced_format: Option<ThmFormat> = None;

    if let Some(texture) = texture {
      synced_format = texture.descriptor_format;
      prepared.push(PreparedFile {
        path: texture.path,
        bytes: texture.bytes,
        expected: texture.expected,
      });
    }

    let path: PathBuf = PathBuf::from(&descriptor.target.path);

    prepared.push(PreparedFile {
      bytes: Self::encode_descriptor(descriptor, &path, synced_format)?,
      path,
      expected: descriptor.target.expected,
    });

    if job.is_cancelled() {
      // A stale target is reported even on cancellation, since the editor has to reload it.
      for file in &prepared {
        FileStamp::check_unchanged(&file.path, file.expected)?;
      }

      return Ok(TextureSaveOutcome {
        outcome: JobOutcome::Cancelled,
        written: Vec::new(),
      });
    }

    Ok(TextureSaveOutcome {
      outcome: JobOutcome::Completed,
      written: Self::publish(assets, prepared)?,
    })
  }

  /// Serializes the descriptor onto the one on disk, so chunks the form does not cover are kept.
  fn encode_descriptor(
    save: &TextureDescriptorSave,
    path: &Path,
    synced_format: Option<ThmFormat>,
  ) -> TauriResult<Vec<u8>> {
    let existing: Option<ThmFile> = match save.target.expected {
      Some(_) => Some(ThmFile::read_from_path(&path)?),
      None => None,
    };

    save.form.to_bytes(existing, synced_format)
  }

  /// Stages every prepared file and publishes them together, returning the written files.
  ///
  /// The commit refuses a file that no longer has the stamp it was read under.
  fn publish(assets: &AssetMountState, prepared: Vec<PreparedFile>) -> TauriResult<Vec<String>> {
    let mut writer: TextureStagedWriter = TextureStagedWriter::default();

    for file in prepared {
      writer.stage_bytes(&file.path, &file.bytes)?;
      writer.expect_unchanged(&file.path, file.expected);
    }

    writer.publish(assets)
  }
}
