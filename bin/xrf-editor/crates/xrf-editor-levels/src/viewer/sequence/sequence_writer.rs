use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::Duration;

use image::RgbaImage;
use xrf_editor_core::TauriResult;
use xrf_job::parallel::prelude::*;
use xrf_renderer::{SequenceEvent, SequenceGBufferFlags, SequenceJob};
use xrf_renderer_contract::{RenderCapture, RenderSequenceCapture};

use crate::viewer::sequence::{SequenceFiles, SequenceOutcome, SequenceSound, SequenceVideo};

// A flag's count of a reference's samples is a `u16`, which every sample holding the flag must not overflow.
const _: () = assert!(SequenceJob::MOST_SAMPLES >> u16::BITS == 0);

/// A frame's samples summed as they come back: the scene's seconds it was drawn at, its colour's sums at its size and
/// how many samples of its flags held each of `SequenceWriter::FLAGS`, at theirs.
struct SequenceSum {
  index: u32,
  time: f64,
  size: SequenceSize,
  colour: Vec<u32>,
  flags_size: SequenceSize,
  flags: Vec<[u16; 3]>,
  samples: u32,
}

/// A picture's pixels across and down.
#[derive(Clone, Copy, PartialEq, Eq)]
struct SequenceSize {
  width: u32,
  height: u32,
}

/// One sample of one frame, as the renderer numbers them.
#[derive(Clone, Copy, PartialEq, Eq)]
struct SequenceSample {
  index: u32,
  sample: u32,
}

/// Writes a sequence's frames into its directory as they come back: `frame-NNN.png`, or for a reference
/// `reference-NNN.png` averaging its samples; beside each, `flags-NNN.png` at the scene's drawn size, holding the share
/// of samples each G-buffer texel was a plant (red), grass (green) or self-moved (blue). At the end it writes
/// `sound.wav` and `sequence.mp4` when asked for.
///
/// The renderer stalls while the writer holds its in-flight frames, so summing and PNG encoding run on the pool
/// ([`SequenceFiles`]).
pub(crate) struct SequenceWriter {
  directory: PathBuf,
  /// Samples each frame is drawn at, one but for a reference, and what its frames' files are named.
  samples: u32,
  kind: &'static str,
  sum: Option<SequenceSum>,
  files: SequenceFiles,
  sound: Option<SequenceSound>,
  video: Option<SequenceVideo>,
  outcome: SequenceOutcome,
}

impl SequenceWriter {
  /// The flags written, each to its channel of the flags' image.
  const FLAGS: [u8; 3] = [
    SequenceGBufferFlags::PLANT,
    SequenceGBufferFlags::GRASS,
    SequenceGBufferFlags::MOVED,
  ];

  /// How long the renderer may tell nothing of a sequence before it counts as gone: a frame of the slowest view, read
  /// back, comes within a few seconds.
  const SILENCE: Duration = Duration::from_secs(60);

  /// A writer of `sequence` into `directory`, which is there and is the sequence's own: a failed sequence removes it.
  pub(crate) fn new(directory: PathBuf, sequence: &RenderSequenceCapture) -> Self {
    Self {
      outcome: SequenceOutcome {
        directory: directory.clone(),
        ..SequenceOutcome::default()
      },
      directory,
      samples: sequence.temporal_samples.unwrap_or(1),
      kind: if sequence.temporal_samples.is_some() {
        "reference"
      } else {
        "frame"
      },
      sum: None,
      files: SequenceFiles::new(),
      sound: None,
      video: None,
    }
  }

  pub(crate) fn with_sound(self, sound: SequenceSound) -> Self {
    Self {
      sound: Some(sound),
      ..self
    }
  }

  pub(crate) fn with_video(self, video: SequenceVideo) -> Self {
    Self {
      video: Some(video),
      ..self
    }
  }

  /// Write each frame from `events` until the sequence finishes, then its sound and video, and wait for its pictures. A
  /// sequence that fails removes its directory, so neither a partial sequence nor its name is left behind.
  ///
  /// # Errors
  ///
  /// Returns an error when the sequence stops, the renderer is silent for `SILENCE`, frames arrive out of order, or a
  /// picture, the sound or the video cannot be written.
  pub(crate) fn receive(mut self, events: &Receiver<SequenceEvent>) -> TauriResult<SequenceOutcome> {
    let written: TauriResult = self.write_all(events);
    // Every picture under way lands before the directory is removed, which a write still going would refill or hold
    // open.
    let pictures: TauriResult = self.files.finish();

    match written.and(pictures) {
      Ok(()) => Ok(self.outcome),
      Err(error) => {
        // Dropping the video waits for its writer to close the file, which would otherwise hold the directory.
        drop(self.video.take());
        drop(self.sound.take());

        if let Err(removal) = fs::remove_dir_all(&self.directory) {
          log::warn!(
            "Could not remove the failed sequence's folder '{}': {removal}",
            self.directory.display()
          );
        }

        Err(error)
      }
    }
  }

  /// Write each frame from `events` until the sequence finishes, then its sound and video.
  fn write_all(&mut self, events: &Receiver<SequenceEvent>) -> TauriResult {
    loop {
      match events.recv_timeout(Self::SILENCE) {
        Ok(SequenceEvent::Shot {
          index,
          sample,
          time,
          picture,
          flags,
        }) => {
          let picture: RenderCapture = picture.read().map_err(|error| error.to_string())?;

          self.take(index, sample.unwrap_or(0), time, picture, &flags)?;
        }
        Ok(SequenceEvent::Finished) => {
          // The sound's thread ends first, having sent the video the rest of its sound.
          if let Some(sound) = self.sound.take() {
            self.outcome.sound = Some(sound.write(&self.directory)?);
          }

          if let Some(video) = self.video.take() {
            self.outcome.video = Some(video.finish()?);
          }

          return Ok(());
        }
        Ok(SequenceEvent::Stopped { error }) => return Err(format!("The sequence stopped: {error}")),
        Err(RecvTimeoutError::Timeout) => {
          return Err(format!(
            "The renderer told nothing of the sequence for {} s",
            Self::SILENCE.as_secs()
          ));
        }
        Err(RecvTimeoutError::Disconnected) => {
          return Err(String::from("The renderer stopped before the sequence finished"));
        }
      }
    }
  }

  /// Take sample `sample` of frame `index`, drawn at scene `time` in seconds. A single-sample frame is written at once;
  /// a reference's samples are summed and written once the last is in.
  fn take(
    &mut self,
    index: u32,
    sample: u32,
    time: f64,
    picture: RenderCapture,
    flags: &SequenceGBufferFlags,
  ) -> TauriResult {
    let due: SequenceSample = self.sum.as_ref().map_or_else(
      || SequenceSample {
        index: self.outcome.times.len() as u32,
        sample: 0,
      },
      |sum| SequenceSample {
        index: sum.index,
        sample: sum.samples,
      },
    );

    if (SequenceSample { index, sample }) != due {
      return Err(format!(
        "The sequence's frame {index} sample {sample} came back where frame {} sample {} was due",
        due.index, due.sample
      ));
    }

    let size: SequenceSize = SequenceSize {
      width: picture.width,
      height: picture.height,
    };
    let flags_size: SequenceSize = SequenceSize {
      width: flags.width,
      height: flags.height,
    };

    if self.samples == 1 {
      let picture: RgbaImage = RgbaImage::from_raw(size.width, size.height, picture.pixels)
        .ok_or_else(|| format!("The sequence's frame {index} does not fill its size"))?;
      let shares: RgbaImage = Self::draw_shares(index, flags_size, 1, &Self::count_once(&flags.flags))?;

      return self.write(index, time, picture, shares);
    }

    let sum: &mut SequenceSum = self.sum.get_or_insert_with(|| SequenceSum {
      index,
      time,
      size,
      colour: vec![0; picture.pixels.len()],
      flags_size,
      flags: vec![[0; 3]; flags.flags.len()],
      samples: 0,
    });

    if sum.size != size || sum.flags_size != flags_size {
      return Err(format!("The sequence's frame {index} changed size between its samples"));
    }

    sum
      .colour
      .par_iter_mut()
      .zip(picture.pixels.par_iter())
      .for_each(|(total, value)| *total += u32::from(*value));
    sum
      .flags
      .par_iter_mut()
      .zip(flags.flags.par_iter())
      .for_each(|(counts, texel)| {
        for (count, flag) in counts.iter_mut().zip(Self::FLAGS) {
          *count += u16::from(texel & flag != 0);
        }
      });
    sum.samples += 1;

    match self.sum.take_if(|sum| sum.samples == self.samples) {
      Some(SequenceSum {
        index,
        time,
        size,
        colour,
        flags_size,
        flags,
        samples,
      }) => {
        let mean: Vec<u8> = colour
          .par_iter()
          .map(|total| ((total + samples / 2) / samples) as u8)
          .collect();
        let picture: RgbaImage = RgbaImage::from_raw(size.width, size.height, mean)
          .ok_or_else(|| format!("The sequence's frame {index} does not fill its size"))?;
        let shares: RgbaImage = Self::draw_shares(index, flags_size, samples, &flags)?;

        self.write(index, time, picture, shares)
      }
      None => Ok(()),
    }
  }

  /// Write frame `index`'s picture and flags, hand the picture to the video, and note it in the outcome.
  fn write(&mut self, index: u32, time: f64, picture: RgbaImage, shares: RgbaImage) -> TauriResult {
    if let Some(video) = &mut self.video {
      video.write_frame(index, &picture)?;
    }

    self.outcome.times.push(time);
    (self.outcome.width, self.outcome.height) = picture.dimensions();
    (self.outcome.flags_width, self.outcome.flags_height) = shares.dimensions();
    self.files.write(
      picture,
      self.directory.join(format!("{}-{index:03}.png", self.kind)),
      "sequence frame",
    )?;
    self.files.write(
      shares,
      self.directory.join(format!("flags-{index:03}.png")),
      "sequence flags",
    )
  }

  /// Per texel, which of `FLAGS` a single sample holds, as counts of 0 or 1.
  fn count_once(flags: &[u8]) -> Vec<[u16; 3]> {
    flags
      .par_iter()
      .map(|texel| Self::FLAGS.map(|flag| u16::from(texel & flag != 0)))
      .collect()
  }

  /// The flags image: each flag's share of `samples` in its channel, alpha opaque.
  fn draw_shares(index: u32, size: SequenceSize, samples: u32, counts: &[[u16; 3]]) -> TauriResult<RgbaImage> {
    let mut shares: Vec<u8> = vec![0; counts.len() * 4];

    shares
      .par_chunks_exact_mut(4)
      .zip(counts.par_iter())
      .for_each(|(texel, [plant, grass, moved])| {
        let share = |count: u16| ((u32::from(count) * 255 + samples / 2) / samples) as u8;

        texel.copy_from_slice(&[share(*plant), share(*grass), share(*moved), 255]);
      });

    RgbaImage::from_raw(size.width, size.height, shares)
      .ok_or_else(|| format!("The sequence's frame {index} flags do not fill their size"))
  }
}
