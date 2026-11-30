use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::sequence::texture_sequence_timing::TextureSequenceTiming;

/// A sequence's frames read off their files, laid out for upload as one texture whose layers are the frames in order,
/// with when each shows.
pub(crate) struct DecodedSequence {
  /// Every frame, one layer each: its `layers` is how many frames the sequence holds.
  pub frames: DecodedTexture,
  pub timing: TextureSequenceTiming,
}

impl DecodedSequence {
  /// How many of the frames left out a sequence's warning names; the rest it counts.
  const NAMED_LEFT_OUT: usize = 3;

  /// Stacks frames, each a flat texture: one whose layout, sides or levels differ from the first's is left out, since
  /// one slot's texture takes every frame in turn; none where no frame is left. What it leaves out is warned of once
  /// for the sequence, with how many frames and the first few by name and why, as a sequence listing many frames
  /// unlike its first would otherwise warn once a frame.
  pub(crate) fn stack(
    reference: &str,
    frames: impl IntoIterator<Item = (String, DecodedTexture)>,
    timing: TextureSequenceTiming,
  ) -> Option<Self> {
    let mut stacked: Option<DecodedTexture> = None;
    let mut listed: usize = 0;
    let mut left_out: Vec<String> = Vec::new();

    for (name, frame) in frames {
      listed += 1;

      if !frame.is_flat() {
        left_out.push(format!("'{name}' (not a flat texture)"));

        continue;
      }

      let Some(first) = &mut stacked else {
        stacked = Some(frame);

        continue;
      };

      if frame.format != first.format
        || frame.width != first.width
        || frame.height != first.height
        || frame.levels.len() != first.levels.len()
      {
        left_out.push(format!("'{name}' ({})", Self::describe(&frame)));

        continue;
      }

      // Each level holds every layer's bytes in turn, which is how an array is uploaded.
      for (level, bytes) in first.levels.iter_mut().zip(frame.levels) {
        level.extend_from_slice(&bytes);
      }

      first.layers += 1;
    }

    if !left_out.is_empty() {
      log::warn!(
        "{}",
        Self::describe_left_out(reference, stacked.as_ref(), listed, &left_out)
      );
    }

    Some(Self {
      frames: stacked?,
      timing,
    })
  }

  /// Frames it holds.
  pub(crate) fn get_count(&self) -> u32 {
    self.frames.layers
  }

  /// The one warning that the sequence `reference` leaves out the frames `left_out`, each named with why, of the
  /// `listed` read, unlike its `first` where one was stacked: how many, the first few, and how many more.
  pub(crate) fn describe_left_out(
    reference: &str,
    first: Option<&DecodedTexture>,
    listed: usize,
    left_out: &[String],
  ) -> String {
    let named: &[String] = &left_out[..left_out.len().min(Self::NAMED_LEFT_OUT)];
    let more: usize = left_out.len() - named.len();
    let unlike: String = first.map_or_else(String::new, |first| {
      format!(", unlike its first frame ({})", Self::describe(first))
    });
    let rest: String = if more > 0 {
      format!(" and {more} more")
    } else {
      String::new()
    };

    format!(
      "Texture sequence '{reference}' leaves out {} of the {listed} frames read{unlike}: {}{rest}",
      left_out.len(),
      named.join(", ")
    )
  }

  /// `frame`'s sides, format and levels, as a warning names them: `512 by 512 Bc3RgbaUnorm in 10 levels`.
  fn describe(frame: &DecodedTexture) -> String {
    format!(
      "{} by {} {:?} in {} levels",
      frame.width,
      frame.height,
      frame.format,
      frame.levels.len()
    )
  }
}
