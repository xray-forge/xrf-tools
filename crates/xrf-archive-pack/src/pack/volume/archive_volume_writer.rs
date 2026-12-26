use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};

use crate::pack::config::ArchivePackConfig;
use crate::pack::events::{ArchivePackEmitter, ArchivePackEvent};
use crate::pack::source::{ArchivePackEntry, ArchivePackPayloads};
use crate::pack::volume::{
  ArchiveAlias, ArchiveAliasCandidate, ArchiveAliasTable, ArchiveEncodedEntry, ArchiveSetFormat, ArchiveSetVolume,
};
use crate::pack::{ArchivePackEntryOutcome, ArchivePackResult};

/// Writes the volumes of one archive set in the format `F`, one at a time, and decides which volume each entry goes to.
pub(crate) struct ArchiveVolumeWriter<'a, F: ArchiveSetFormat> {
  config: &'a ArchivePackConfig,
  emitter: &'a ArchivePackEmitter<'a>,
  /// Source of the entries' bytes, read again to confirm an alias.
  payloads: &'a ArchivePackPayloads<'a>,
  format: &'a F,
  volume: Option<F::Volume>,
  path: PathBuf,
  /// Files written to the open volume, without the directory rows.
  entries: usize,
  /// Payloads of the open volume that identical entries can share.
  aliases: ArchiveAliasTable<'a, <F::Volume as ArchiveSetVolume>::Location>,
  result: ArchivePackResult,
}

impl<'a, F: ArchiveSetFormat> ArchiveVolumeWriter<'a, F> {
  /// Creates the writer and opens the first volume of the set.
  pub(crate) fn open(
    config: &'a ArchivePackConfig,
    emitter: &'a ArchivePackEmitter<'a>,
    payloads: &'a ArchivePackPayloads<'a>,
    format: &'a F,
  ) -> XrfResult<Self> {
    let mut writer: Self = Self {
      config,
      emitter,
      payloads,
      format,
      volume: None,
      path: PathBuf::new(),
      entries: 0,
      aliases: ArchiveAliasTable::new(),
      result: ArchivePackResult::default(),
    };

    writer.open_volume()?;

    Ok(writer)
  }

  /// Writes one encoded entry, as an alias when the open volume holds an identical payload.
  pub(crate) fn write_entry(&mut self, entry: &'a ArchivePackEntry, encoded: &F::Entry) -> XrfResult {
    let size_real: u64 = encoded.get_contents().len() as u64;

    self.result.size_source += size_real;

    // An alias works only in the volume holding the payload. In the next volume the entry is written in full.
    if let Some(ArchiveAliasCandidate { source, alias }) =
      self
        .aliases
        .find(self.payloads, encoded.get_contents(), encoded.get_crc())?
    {
      if self.fits(self.get_volume()?.measure_with(&entry.name, None)?) {
        self.get_volume_mut()?.write_alias(&entry.name, &alias.location)?;
        self.place(
          entry,
          ArchivePackEntryOutcome::Aliased { source: &source.name },
          size_real,
          alias.size_compressed,
        );

        return Ok(());
      }

      self.start_next_volume()?;
    }

    self.make_room_for(&entry.name, encoded)?;

    let size_compressed: u64 = encoded.get_size_compressed();
    let location: <F::Volume as ArchiveSetVolume>::Location =
      self.get_volume_mut()?.write_entry(&entry.name, encoded)?;

    self.place(entry, encoded.get_outcome(), size_real, size_compressed);
    self.aliases.record(
      entry,
      size_real,
      encoded.get_crc(),
      ArchiveAlias {
        location,
        size_compressed,
      },
    );

    Ok(())
  }

  /// Closes the open volume and returns the result of the set.
  pub(crate) fn finish(mut self) -> XrfResult<ArchivePackResult> {
    self.close_volume()?;

    Ok(self.result)
  }

  /// Returns the result of a run stopped between entries, leaving the open volume unclosed.
  ///
  /// Closing it would produce a valid archive with missing entries, which is worse than a visibly unfinished file.
  pub(crate) fn abandon(self) -> ArchivePackResult {
    self.result
  }

  /// Counts and reports one entry after its bytes are written, so a failed write does neither.
  fn place(
    &mut self,
    entry: &ArchivePackEntry,
    outcome: ArchivePackEntryOutcome<'_>,
    size_real: u64,
    size_compressed: u64,
  ) {
    self.entries += 1;
    self.result.record_outcome(outcome);
    self.emitter.emit(ArchivePackEvent::Entry {
      name: &entry.name,
      outcome,
      size_real,
      size_compressed,
    });
  }

  /// Opens the next volume when the entry does not fit in the current one.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for an entry that does not fit even in an empty volume.
  fn make_room_for(&mut self, name: &str, encoded: &F::Entry) -> XrfResult {
    if self.entries > 0 && !self.fits(self.get_volume()?.measure_with(name, Some(encoded))?) {
      self.start_next_volume()?;
    }

    let size: u64 = self.get_volume()?.measure_with(name, Some(encoded))?;

    match self.config.volume_settings.get_volume_cap() {
      Some(maximum) if size > maximum => Err(XrfError::invalid(format!(
        "File '{name}' needs a volume of {size} bytes to itself, past the configured maximum volume size of {maximum} \
         bytes"
      ))),
      _ => Ok(()),
    }
  }

  /// Returns whether a volume of `size` bytes is within the cap.
  fn fits(&self, size: u64) -> bool {
    self
      .config
      .volume_settings
      .get_volume_cap()
      .is_none_or(|maximum| size <= maximum)
  }

  fn open_volume(&mut self) -> XrfResult {
    self.path = self
      .config
      .destination
      .join(self.config.volume_name(self.result.volumes.len()));
    self.aliases.reset();
    self.entries = 0;

    // Recorded before the file is created, because creating it replaces whatever stood at the path.
    self.result.volumes_opened.push(self.path.clone());
    self.emitter.emit(ArchivePackEvent::VolumeOpened { path: &self.path });
    self.volume = Some(self.format.create_volume(&self.path)?);

    Ok(())
  }

  fn close_volume(&mut self) -> XrfResult {
    let Some(volume) = self.volume.take() else {
      return Ok(());
    };
    let size: u64 = volume.close()?;

    self.emitter.emit(ArchivePackEvent::VolumeClosed {
      path: &self.path,
      size,
      entries: self.entries,
    });

    self.result.volumes.push(self.path.clone());
    self.result.size_written += size;

    Ok(())
  }

  /// Closes the open volume and opens the next one of the set.
  fn start_next_volume(&mut self) -> XrfResult {
    self.close_volume()?;

    self.open_volume()
  }

  fn get_volume(&self) -> XrfResult<&F::Volume> {
    self.volume.as_ref().ok_or_else(Self::describe_no_volume)
  }

  fn get_volume_mut(&mut self) -> XrfResult<&mut F::Volume> {
    self.volume.as_mut().ok_or_else(Self::describe_no_volume)
  }

  fn describe_no_volume() -> XrfError {
    XrfError::internal("An archive entry was placed with no volume open")
  }
}
