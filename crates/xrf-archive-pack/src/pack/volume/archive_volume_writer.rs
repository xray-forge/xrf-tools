use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};

use crate::pack::config::ArchivePackConfig;
use crate::pack::events::{ArchivePackEmitter, ArchivePackEvent};
use crate::pack::source::{ArchivePackEntry, ArchivePackPayloads};
use crate::pack::volume::{
  ArchiveAlias, ArchiveAliasCandidate, ArchiveAliasTable, ArchiveEncodedEntry, ArchiveSetFormat, ArchiveSetVolume,
};
use crate::pack::{ArchivePackEntryOutcome, ArchivePackResult};

/// Writes the volumes of one archive set, one at a time, in whatever format `F` lays them out.
///
/// Entries arrive one by one and the writer decides where each lands, so nothing here knows the source tree or how
/// long the run took: [`Self::finish`] reports only what was observed writing, and the caller composes the rest.
///
/// Every placement is counted and said once, from the one outcome that decided it, so the summary and the transcript
/// cannot describe the same entry two different ways.
pub(crate) struct ArchiveVolumeWriter<'a, F: ArchiveSetFormat> {
  config: &'a ArchivePackConfig,
  emitter: &'a ArchivePackEmitter<'a>,
  /// Where this run's entries are read from, which is one answer for the whole set rather than one per entry.
  payloads: &'a ArchivePackPayloads<'a>,
  format: &'a F,
  volume: Option<F::Volume>,
  path: PathBuf,
  /// Files written to the open volume, as opposed to the directories every volume repeats.
  entries: usize,
  /// Borrows the entries written so far; the source table they belong to outlives the writer.
  aliases: ArchiveAliasTable<'a, <F::Volume as ArchiveSetVolume>::Location>,
  result: ArchivePackResult,
}

impl<'a, F: ArchiveSetFormat> ArchiveVolumeWriter<'a, F> {
  /// Open the first volume of the set.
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

  /// Place one encoded entry in a volume, the one holding its twin first, and write it there.
  pub(crate) fn write_entry(&mut self, entry: &'a ArchivePackEntry, encoded: &F::Entry) -> XrfResult {
    let size_real: u64 = encoded.get_contents().len() as u64;

    self.result.size_source += size_real;

    // An alias costs a row and no payload, but only in the volume holding the payload it points at: moving the entry
    // on turns it back into a copy, so this volume is offered it first.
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

  /// Close the volume still open and report what the set came to.
  pub(crate) fn finish(mut self) -> XrfResult<ArchivePackResult> {
    self.close_volume()?;

    Ok(self.result)
  }

  /// What was written so far, abandoning the volume in progress.
  ///
  /// For a run that stopped between entries. The open volume is intentionally not closed: closing it would produce a
  /// structurally valid archive that is missing entries, which is a worse thing to leave behind than an obviously
  /// unfinished file.
  pub(crate) fn abandon(self) -> ArchivePackResult {
    self.result
  }

  /// Book one entry as placed: count it and say it, from the one outcome that decided both.
  ///
  /// Called once per entry, after its bytes are wherever they are going to be, so a run that fails writing them has
  /// neither counted nor claimed the entry.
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

  /// Make room in a volume for an entry, closing the current one when that is what it takes.
  ///
  /// Closing is the ordinary answer to a full volume. It is not an answer to an entry no empty volume could hold: the
  /// next volume would open with the same repeated parts and reject it too, so the pack stops instead of publishing a
  /// volume past the cap it advertised.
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

  /// Whether a volume of `size` bytes is within the cap.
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

    // Recorded and said before the file is created rather than after it is closed: from here on the path exists and
    // has replaced whatever stood there, so a run that stops has still touched it.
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

  /// Close the volume being written and open the next one of the set.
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
