/// Compares and copies the bytes of a match.
pub struct MatchBytes;

impl MatchBytes {
  /// Bytes a copy writes at a time, and the most it may write past its end. A match nearer than this is written as a
  /// step of its repeating bytes at a time.
  const COPY_STEP: usize = 16;

  /// Bytes compared at a time once the first eight agree.
  const COMPARE_STEP: usize = 32;

  /// For each distance under eight, what a match's first `distance` bytes are multiplied by to repeat them over a step:
  /// a one at every multiple of `distance` bytes.
  const REPEATS: [u128; size_of::<u64>()] = {
    let mut repeats: [u128; size_of::<u64>()] = [0; _];
    let mut distance: usize = 1;

    while distance < size_of::<u64>() {
      let mut at: usize = 0;

      while at < Self::COPY_STEP {
        repeats[distance] |= 1 << (at * 8);
        at += distance;
      }

      distance += 1;
    }

    repeats
  };

  /// How many bytes two slices share from their start.
  #[inline]
  pub fn common_prefix(first: &[u8], second: &[u8]) -> usize {
    let limit: usize = first.len().min(second.len());
    let (first, second) = (&first[..limit], &second[..limit]);
    let mut length: usize = 0;

    while let (Some(left), Some(right)) = (first[length..].first_chunk(), second[length..].first_chunk()) {
      let difference: u64 = u64::from_le_bytes(*left) ^ u64::from_le_bytes(*right);

      // Most comparisons end here, in the first eight bytes.
      if difference != 0 {
        return length + (difference.trailing_zeros() / u8::BITS) as usize;
      }

      length += size_of::<u64>();

      while let (Some(left), Some(right)) = (
        first[length..].first_chunk::<{ Self::COMPARE_STEP }>(),
        second[length..].first_chunk::<{ Self::COMPARE_STEP }>(),
      ) && left == right
      {
        length += Self::COMPARE_STEP;
      }
    }

    while length < limit && first[length] == second[length] {
      length += 1;
    }

    length
  }

  /// Copies `length` bytes from `from` to `to`, further on in the same buffer, as one byte after another would be: a
  /// match longer than its distance reads what it has just written.
  ///
  /// May overwrite up to 15 bytes past the copy, so whatever follows it must not be written yet.
  ///
  /// # Panics
  ///
  /// Panics where `from` is not before `to`, or the copy ends past the buffer.
  #[inline]
  pub fn copy(buffer: &mut [u8], from: usize, to: usize, length: usize) {
    let distance: usize = to - from;

    assert!(
      distance > 0 && length <= buffer.len() - to,
      "a match lies inside its buffer"
    );

    if distance >= Self::COPY_STEP
      && let Some(window) = buffer.get_mut(from..to + length + Self::COPY_STEP)
    {
      return Self::copy_by_steps::<{ Self::COPY_STEP }>(window, distance, length);
    }

    match buffer.get_mut(from..to + length + Self::COPY_STEP) {
      Some(window) if distance >= size_of::<u64>() => {
        Self::copy_by_steps::<{ size_of::<u64>() }>(window, distance, length);
      }
      Some(window) => Self::copy_repeating(window, distance, length),
      None => Self::copy_by_bytes(buffer, from, to, length),
    }
  }

  /// Copies `STEP` bytes at a time, each step read whole before it is written, so `distance` must be at least `STEP`.
  /// `window` starts at the bytes copied from and holds the copy and a step past it.
  #[inline]
  fn copy_by_steps<const STEP: usize>(window: &mut [u8], distance: usize, length: usize) {
    let mut done: usize = 0;

    while done < length {
      let Some(step) = window[done..].first_chunk::<STEP>().copied() else {
        break;
      };

      window[distance + done..distance + done + STEP].copy_from_slice(&step);
      done += STEP;
    }
  }

  /// Copies a match nearer than eight bytes, where `window` starts at the bytes copied from and holds the copy and a
  /// step past it.
  ///
  /// The bytes repeat every `distance`: a step of them is made once, the first `distance` multiplied out over it with
  /// no carry between copies, and written again at each multiple of `distance` it fills. A run of one byte copies 5.8
  /// to 8 times as fast as byte by byte or by doubling copies, of four bytes 3 times.
  #[inline]
  fn copy_repeating(window: &mut [u8], distance: usize, length: usize) {
    let mut done: usize = 0;
    let Some(&first) = window.first_chunk::<{ size_of::<u64>() }>() else {
      return;
    };
    let repeated: u64 = u64::from_le_bytes(first) & (u64::MAX >> ((size_of::<u64>() - distance) * 8));
    let pattern: [u8; Self::COPY_STEP] = u128::from(repeated).wrapping_mul(Self::REPEATS[distance]).to_le_bytes();
    let stride: usize = Self::COPY_STEP - Self::COPY_STEP % distance;

    while done < length {
      let Some(step) = window[distance + done..].first_chunk_mut::<{ Self::COPY_STEP }>() else {
        break;
      };

      *step = pattern;
      done += stride;
    }
  }

  /// Copies as [`Self::copy`] does where the buffer has no room for a whole step past the copy.
  #[cold]
  fn copy_by_bytes(buffer: &mut [u8], from: usize, to: usize, length: usize) {
    let distance: usize = to - from;

    if length <= Self::COPY_STEP {
      for offset in 0..length {
        buffer[to + offset] = buffer[from + offset];
      }

      return;
    }

    // What is copied doubles the stretch that can be copied next, so a long run takes few steps.
    let mut done: usize = 0;

    while done < length {
      let step: usize = (distance + done).min(length - done);

      buffer.copy_within(from..from + step, to + done);
      done += step;
    }
  }
}

#[cfg(test)]
mod tests {
  use super::MatchBytes;

  #[test]
  fn counts_the_bytes_two_slices_share() {
    let source: Vec<u8> = (0..100).collect();

    for length in 0..=source.len() {
      let mut other: Vec<u8> = source.clone();

      if let Some(byte) = other.get_mut(length) {
        *byte ^= 0x80;
      }

      assert_eq!(MatchBytes::common_prefix(&source, &other), length);
      assert_eq!(MatchBytes::common_prefix(&source[..length], &source), length);
    }
  }

  #[test]
  fn copies_as_one_byte_after_another_at_every_distance_and_length() {
    for distance in 1..40 {
      for length in 0..80 {
        for room in [0, 7, 40] {
          let mut copied: Vec<u8> = (0..distance as u8).collect();

          copied.resize(distance + length + room, 0xff);

          let mut expected: Vec<u8> = copied.clone();

          for offset in 0..length {
            expected[distance + offset] = expected[offset];
          }

          MatchBytes::copy(&mut copied, 0, distance, length);

          let end: usize = distance + length;

          assert_eq!(
            copied[..end],
            expected[..end],
            "distance {distance}, length {length}, room {room}"
          );
        }
      }
    }
  }
}
