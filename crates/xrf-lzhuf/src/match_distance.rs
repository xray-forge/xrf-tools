use xrf_error::XrfResult;

use crate::bits::{BitReader, BitWriter};

/// Variable-width coding of match distances, shared by both directions of the codec.
///
/// A distance spends nine leading bits and then a remainder of up to five more: the nearer it is, the fewer. The
/// leading bits name the bucket and so the remainder's width, as `DecodePosition` reads them through `d_code` and
/// `d_len` in `LzHuf.cpp`.
pub(crate) struct MatchDistance;

impl MatchDistance {
  /// Leading bits every distance spends before its bucket-specific remainder.
  pub(crate) const LEADING_BIT_COUNT: u32 = 9;

  /// Added to a distance's high bits to lead it, per bucket: a distance of bucket `bits` leads with
  /// `(distance >> bits) + LEADING_OFFSETS[bits]`.
  const LEADING_OFFSETS: [u16; 6] = [0, 0x020, 0x060, 0x0c0, 0x120, 0x180];

  /// Read a distance: nine leading bits select a bucket, which names the remaining bits to read.
  pub(crate) fn read(reader: &mut BitReader<'_>) -> XrfResult<u16> {
    let leading: u16 = reader.read_bits(Self::LEADING_BIT_COUNT)?;
    let bits: u32 = Self::get_remainder_bits_of_leading(leading);
    let high: u16 = (leading - Self::LEADING_OFFSETS[bits as usize]) << bits;

    Ok(high | reader.read_bits(bits)?)
  }

  /// Write a distance inside the window as its leading bits and the remainder they promise.
  pub(crate) fn write(distance: u16, writer: &mut BitWriter) -> XrfResult<()> {
    let bits: u32 = Self::get_remainder_bits_of_distance(distance);
    let leading: u16 = (distance >> bits) + Self::LEADING_OFFSETS[bits as usize];

    writer.write_bits(u32::from(leading), Self::LEADING_BIT_COUNT)?;
    writer.write_bits(u32::from(distance & ((1 << bits) - 1)), bits)
  }

  /// Remainder bits that follow a distance's leading bits.
  fn get_remainder_bits_of_leading(leading: u16) -> u32 {
    match leading {
      0..=63 => 0,
      64..=159 => 1,
      160..=287 => 2,
      288..=383 => 3,
      384..=479 => 4,
      // `leading` never exceeds nine bits, so this is the final bucket rather than an open end.
      _ => 5,
    }
  }

  /// Remainder bits a distance is written with, which widen as distances grow.
  fn get_remainder_bits_of_distance(distance: u16) -> u32 {
    match distance {
      0..=63 => 0,
      64..=255 => 1,
      256..=767 => 2,
      768..=1535 => 3,
      1536..=3071 => 4,
      _ => 5,
    }
  }
}

#[cfg(test)]
mod tests {
  use crate::bits::{BitReader, BitWriter};
  use crate::lzhuf_constants::RING_BUFFER_SIZE;
  use crate::match_distance::MatchDistance;

  /// The bytes one distance writes.
  fn written(distance: u16) -> Vec<u8> {
    let mut writer: BitWriter = BitWriter::with_capacity(2);

    MatchDistance::write(distance, &mut writer).expect("writes");

    writer.finish()
  }

  #[test]
  fn spends_fewer_bits_on_near_distances() {
    // Nine bits pad to two bytes, fourteen do too: the width shows in the leading bits read back.
    assert_eq!(written(0), [0b0000_0000, 0b0000_0000]);
    assert_eq!(written(63), [0b0001_1111, 0b1000_0000]);
    assert_eq!(MatchDistance::get_remainder_bits_of_distance(63), 0);
    assert_eq!(MatchDistance::get_remainder_bits_of_distance(64), 1);
    assert_eq!(MatchDistance::get_remainder_bits_of_distance(4095), 5);
  }

  #[test]
  fn keeps_every_bucket_inside_the_history_window() {
    for leading in 0..(1u16 << MatchDistance::LEADING_BIT_COUNT) {
      // The leading bits, then a remainder of all ones: the widest distance they can name.
      let mut writer: BitWriter = BitWriter::with_capacity(2);

      writer
        .write_bits(u32::from(leading), MatchDistance::LEADING_BIT_COUNT)
        .expect("writes");
      writer.write_bits(0b1_1111, 5).expect("writes");

      let bytes: Vec<u8> = writer.finish();
      let widest: u16 = MatchDistance::read(&mut BitReader::new(&bytes)).expect("reads");

      assert!(
        usize::from(widest) < RING_BUFFER_SIZE,
        "distance {widest} from leading bits {leading:#011b} escapes the window"
      );
    }
  }

  /// The property the encoder depends on: whatever it writes, the decoder reads back unchanged.
  #[test]
  fn writing_and_reading_round_trips_every_distance() {
    for distance in 0..RING_BUFFER_SIZE as u16 {
      let bytes: Vec<u8> = written(distance);
      let mut reader: BitReader<'_> = BitReader::new(&bytes);

      assert_eq!(MatchDistance::read(&mut reader).expect("reads"), distance);
    }
  }
}
