use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
#[cfg(windows)]
use std::time::Duration;

use xrf_editor_core::TauriResult;
use xrf_image::RgbaImage;
use xrf_renderer_contract::RenderSequenceCapture;

use crate::viewer::recording::writer::MediaProbe;
#[cfg(windows)]
use crate::viewer::recording::writer::{RecordFormat, RecordSample, RecordSoundFormat, RecordSummary, RecordWriter};
#[cfg(windows)]
use crate::viewer::sequence::SequenceSound;
use crate::viewer::sequence::{SequenceSoundChunk, SequenceVideoOutcome};

/// Writes a sequence as `sequence.mp4` in its directory while it is captured.
///
/// Frame `k` is shown from `k × step` for one step, and the sound starts with the first frame, so each frame plays with
/// its camera's sound. The writer waits for neither stream, because sound can be seconds late while a level's walls
/// build; each frame is written after the sound received so far. An odd-sized frame loses its last column or row,
/// because H.264 rejects odd sizes.
pub(crate) struct SequenceVideo {
  file: PathBuf,
  step: f64,
  /// Sender of the sound, kept until [`Self::take_sound`], and its receiver.
  sound: Option<Sender<SequenceSoundChunk>>,
  heard: Receiver<SequenceSoundChunk>,
  is_heard: bool,
  /// Size of the first frame, and the writer opened with it.
  size: Option<(u32, u32)>,
  #[cfg(windows)]
  writer: Option<RecordWriter>,
}

impl SequenceVideo {
  pub(crate) const FILE: &'static str = "sequence.mp4";

  /// Creates a video of `sequence`'s frames in `directory`.
  ///
  /// # Errors
  ///
  /// Returns the error of `probe` when no video can be written here.
  pub(crate) fn new(sequence: &RenderSequenceCapture, probe: &MediaProbe, directory: &Path) -> TauriResult<Self> {
    probe.load()?;

    let (sound, heard) = channel();

    Ok(Self {
      file: directory.join(Self::FILE),
      step: f64::from(sequence.step),
      sound: Some(sound),
      heard,
      is_heard: false,
      size: None,
      #[cfg(windows)]
      writer: None,
    })
  }

  /// Takes the sender for the sequence's rendered sound, once. A video whose sender is not taken before its first frame
  /// is silent.
  pub(crate) fn take_sound(&mut self) -> Option<Sender<SequenceSoundChunk>> {
    let sound: Option<Sender<SequenceSoundChunk>> = self.sound.take();

    self.is_heard |= sound.is_some();

    sound
  }

  /// Writes frame `index` after the sound received so far; the first frame opens the file at its size.
  ///
  /// # Errors
  ///
  /// Returns an error when the frame is too small or differs in size from the first, or the video cannot be written.
  pub(crate) fn write_frame(&mut self, index: u32, picture: &RgbaImage) -> TauriResult {
    #[cfg(windows)]
    {
      self.write_frame_windows(index, picture)
    }

    #[cfg(not(windows))]
    {
      let _ = (
        index,
        picture,
        &self.file,
        &self.heard,
        self.size,
        self.step,
        self.is_heard,
      );

      Err(MediaProbe::MEDIA_FOUNDATION.load().err().unwrap_or_default())
    }
  }

  /// Writes the rest of the sound once its thread has ended, and closes the file.
  ///
  /// # Errors
  ///
  /// Returns an error when no frame arrived, or the video cannot be finished.
  pub(crate) fn finish(self) -> TauriResult<SequenceVideoOutcome> {
    #[cfg(windows)]
    {
      self.finish_windows()
    }

    #[cfg(not(windows))]
    {
      Err(MediaProbe::MEDIA_FOUNDATION.load().err().unwrap_or_default())
    }
  }
}

#[cfg(windows)]
impl SequenceVideo {
  fn write_frame_windows(&mut self, index: u32, picture: &RgbaImage) -> TauriResult {
    let size: (u32, u32) = picture.dimensions();
    let (width, height) = (size.0 & !1, size.1 & !1);

    match self.size {
      None => {
        if width == 0 || height == 0 {
          return Err(format!(
            "The sequence's {}×{} frames are too small for a video",
            size.0, size.1
          ));
        }

        // A sound not taken by now never arrives; dropping its sender keeps `finish` from waiting for it.
        self.sound = None;
        self.size = Some(size);
        self.writer = Some(RecordWriter::start(
          self.file.clone(),
          RecordFormat {
            width,
            height,
            frame: self.get_time(1),
            sound: self.is_heard.then_some(RecordSoundFormat {
              rate: SequenceSound::RATE,
              channels: 2,
            }),
          },
        )?);
      }
      Some(first) if first != size => {
        return Err(format!(
          "The sequence's frame {index} is {}×{}, its first {}×{}",
          size.0, size.1, first.0, first.1
        ));
      }
      Some(_) => {}
    }

    let (time, end) = (self.get_time(index), self.get_time(index + 1));
    let writer: &mut RecordWriter = self.writer.as_mut().ok_or("The sequence's video stopped")?;

    // Sound received so far is written before the frame, to interleave the two where possible.
    while let Ok(chunk) = self.heard.try_recv() {
      Self::write_sound(writer, chunk)?;
    }

    writer.write(RecordSample::Frame {
      bgra: Self::copy_bgra(picture, width, height),
      time,
      duration: end - time,
    })
  }

  fn finish_windows(mut self) -> TauriResult<SequenceVideoOutcome> {
    let mut writer: RecordWriter = self
      .writer
      .take()
      .ok_or("The sequence drew no frame to make a video of")?;
    let (width, height) = self.size.map_or((0, 0), |(width, height)| (width & !1, height & !1));

    // This writes the sound rendered after the last frame and ends when the sound's thread drops its sender.
    for chunk in &self.heard {
      Self::write_sound(&mut writer, chunk)?;
    }

    let summary: RecordSummary = writer.finish()?;

    Ok(SequenceVideoOutcome {
      file: self.file,
      frames: summary.frames,
      duration: summary.duration.as_secs_f64(),
      width,
      height,
      encoder: summary.encoder,
    })
  }

  fn write_sound(writer: &mut RecordWriter, chunk: SequenceSoundChunk) -> TauriResult {
    writer.write(RecordSample::Sound {
      samples: chunk.samples,
      at: chunk.at,
    })
  }

  fn get_time(&self, index: u32) -> Duration {
    Duration::from_secs_f64(f64::from(index) * self.step)
  }

  /// Copies the top-left `width` by `height` of `picture` as BGRA.
  ///
  /// Rows are copied whole and red and blue swapped in place, a loop the compiler vectorizes, because a fullscreen
  /// frame is 29 MB.
  pub(crate) fn copy_bgra(picture: &RgbaImage, width: u32, height: u32) -> Vec<u8> {
    let (row, kept) = (picture.width() as usize * 4, width as usize * 4);
    let mut bgra: Vec<u8> = Vec::with_capacity(kept * height as usize);

    for pixels in picture.as_raw().chunks_exact(row).take(height as usize) {
      bgra.extend_from_slice(&pixels[..kept]);
    }

    for pixel in bgra.as_chunks_mut::<4>().0 {
      pixel.swap(0, 2);
    }

    bgra
  }
}
