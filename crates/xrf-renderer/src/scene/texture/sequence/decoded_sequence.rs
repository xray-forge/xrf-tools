use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::sequence::texture_sequence_frame::TextureSequenceFrame;
use crate::scene::texture::sequence::texture_sequence_timing::TextureSequenceTiming;

/// A sequence's frames read off their files, laid out for upload as one texture whose layers are the frames in order,
/// with when each shows.
pub(crate) struct DecodedSequence {
  /// Every frame, one layer each: its `layers` is how many frames the sequence holds.
  pub frames: DecodedTexture,
  pub timing: TextureSequenceTiming,
}

impl DecodedSequence {
  /// Number of left-out frames named in a sequence warning; the rest are counted.
  const NAMED_LEFT_OUT: usize = 3;

  /// Stacks the frames read from their DDS files into one texture, each cut by its own dropped levels, as stored when
  /// every frame has the first's layout, size and levels. The engine binds each frame as a texture of its own, so
  /// frames unlike each other play too: then every frame is expanded to eight bits a channel at the largest width and
  /// height among them, in the most levels a frame of that size has. A frame that does not decode or is not flat is
  /// left out with one warning a sequence; `None` when no frame remains.
  pub(crate) fn read(
    reference: &str,
    frames: impl IntoIterator<Item = TextureSequenceFrame>,
    timing: TextureSequenceTiming,
  ) -> Option<Self> {
    let mut listed: usize = 0;
    let mut left_out: Vec<String> = Vec::new();
    let mut read: Vec<(TextureSequenceFrame, DecodedTexture)> = Vec::new();

    for frame in frames {
      listed += 1;

      match DecodedTexture::from_dds(&frame.bytes) {
        Ok(texture) if texture.is_flat() => {
          let texture: DecodedTexture = texture.without_levels(frame.dropped_levels);

          read.push((frame, texture));
        }
        Ok(_) => left_out.push(format!("'{}' (not a flat texture)", frame.name)),
        Err(error) => left_out.push(format!("'{}' ({error})", frame.name)),
      }
    }

    let is_alike: bool = read.windows(2).all(|pair| Self::is_alike(&pair[0].1, &pair[1].1));
    let stacked: Option<DecodedTexture> = if is_alike {
      Self::stack(read.into_iter().map(|(_, texture)| texture))
    } else {
      Self::expand(reference, read, &mut left_out)
    };

    if !left_out.is_empty() {
      log::warn!("{}", Self::describe_left_out(reference, listed, &left_out));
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

  /// Describes the frames `left_out` of sequence `reference`: the count, the first few with reasons, and how many more.
  pub(crate) fn describe_left_out(reference: &str, listed: usize, left_out: &[String]) -> String {
    let named: &[String] = &left_out[..left_out.len().min(Self::NAMED_LEFT_OUT)];
    let more: usize = left_out.len() - named.len();
    let rest: String = if more > 0 {
      format!(" and {more} more")
    } else {
      String::new()
    };

    format!(
      "Texture sequence '{reference}' leaves out {} of the {listed} frames read: {}{rest}",
      left_out.len(),
      named.join(", ")
    )
  }

  /// Expands every frame of `read` to eight bits a channel at the sequence's largest sides, a frame that does not
  /// expand added to `left_out`.
  fn expand(
    reference: &str,
    read: Vec<(TextureSequenceFrame, DecodedTexture)>,
    left_out: &mut Vec<String>,
  ) -> Option<DecodedTexture> {
    let width: u32 = read.iter().map(|(_, texture)| texture.width).max()?;
    let height: u32 = read.iter().map(|(_, texture)| texture.height).max()?;
    let levels: u32 = read
      .iter()
      .filter(|(_, texture)| (texture.width, texture.height) == (width, height))
      .map(|(_, texture)| texture.levels.len() as u32)
      .max()
      .unwrap_or(1);

    log::info!(
      "Texture sequence '{reference}' mixes frame layouts ({}), so its {} frames play expanded to {width} by {height} \
       Rgba8Unorm in {levels} levels",
      Self::describe_layouts(&read),
      read.len()
    );

    let expanded = read.into_iter().filter_map(|(frame, _)| {
      match DecodedTexture::from_dds_expanded(&frame.bytes, frame.dropped_levels, (width, height), levels) {
        Ok(texture) => Some(texture),
        Err(error) => {
          left_out.push(format!("'{}' ({error})", frame.name));

          None
        }
      }
    });

    Self::stack(expanded)
  }

  /// Stacks frames of one layout as the layers of one texture, in order; `None` for no frame.
  fn stack(frames: impl IntoIterator<Item = DecodedTexture>) -> Option<DecodedTexture> {
    let mut frames = frames.into_iter();
    let mut stacked: DecodedTexture = frames.next()?;

    for frame in frames {
      // Each level holds every layer's bytes in turn, which is how an array is uploaded.
      for (level, bytes) in stacked.levels.iter_mut().zip(frame.levels) {
        level.extend_from_slice(&bytes);
      }

      stacked.layers += 1;
    }

    Some(stacked)
  }

  /// Whether two frames share one layout, size and level count, so they stack as stored.
  fn is_alike(first: &DecodedTexture, second: &DecodedTexture) -> bool {
    first.format == second.format
      && first.width == second.width
      && first.height == second.height
      && first.levels.len() == second.levels.len()
  }

  /// Describes the distinct layouts among `read`, in the order first met, such as `512 by 512 Bc3RgbaUnorm in 10 levels,
  /// 512 by 512 Bc1RgbaUnorm in 10 levels`.
  fn describe_layouts(read: &[(TextureSequenceFrame, DecodedTexture)]) -> String {
    let mut layouts: Vec<String> = Vec::new();

    for (_, texture) in read {
      let layout: String = format!(
        "{} by {} {:?} in {} levels",
        texture.width,
        texture.height,
        texture.format,
        texture.levels.len()
      );

      if !layouts.contains(&layout) {
        layouts.push(layout);
      }
    }

    layouts.join(", ")
  }
}
