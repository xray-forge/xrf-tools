use std::path::{Path, PathBuf};

use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::{AssetMountState, FileStamp};
use xrf_job::{JobHandle, JobOutcome};
use xrf_thm::{ThmFile, ThmFormat};

use crate::edit::{TextureDescriptorSave, TextureSaveOutcome, TextureStagedWriter, TextureWrite};

/// One file the save has built and not yet published, with the stamp it was read under.
struct PreparedFile {
  path: PathBuf,
  bytes: Vec<u8>,
  expected: Option<FileStamp>,
}

/// Publishing what the editor changed: the descriptor, and the base texture with it where what it holds changed.
pub(crate) struct TextureSaver;

impl TextureSaver {
  /// Writes a node's descriptor and, when given, its texture, each staged beside its target and renamed over it,
  /// through `assets`: one commit, all or none, where a writable mount holds them. A written texture makes the
  /// descriptor name its format, where the descriptor can name it at all.
  ///
  /// # Errors
  ///
  /// Returns an error when a target changed since it was read, when the descriptor cannot be built or serialized, or
  /// when a staged write cannot be moved into place.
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
      // A stale target is a request the editor got wrong, reported over a cancellation, which would lose the reason to
      // reload.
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

  /// The descriptor as bytes, built onto whatever is on disk so every chunk the form does not model survives.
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

  /// Stages every prepared file beside its target and publishes them together through `assets`, each refused inside the
  /// commit where it no longer carries the stamp it was read under, returning the written files.
  fn publish(assets: &AssetMountState, prepared: Vec<PreparedFile>) -> TauriResult<Vec<String>> {
    let mut writer: TextureStagedWriter = TextureStagedWriter::default();

    for file in prepared {
      writer.stage_bytes(&file.path, &file.bytes)?;
      writer.expect_unchanged(&file.path, file.expected);
    }

    writer.publish(assets)
  }
}
