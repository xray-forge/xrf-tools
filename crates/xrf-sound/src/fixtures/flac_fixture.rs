/// FLAC sounds written by hand, without compression.
pub struct FlacFixture;

impl FlacFixture {
  /// Samples per channel of every frame but the last.
  const BLOCK_SIZE: u16 = 4096;

  /// Returns a 16-bit FLAC file of `samples`, interleaved over `channels`.
  pub fn sound(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    let length: u64 = (samples.len() / usize::from(channels)) as u64;
    // Rate in 20 bits, channels less one in 3, bits a sample less one in 5 and the length in 36.
    let format: u64 = (u64::from(rate) << 44) | (u64::from(channels - 1) << 41) | (15 << 36) | length;
    let mut bytes: Vec<u8> = b"fLaC".to_vec();

    // The only block of metadata, STREAMINFO, which leaves the sizes of the frames and the checksum of the audio unset.
    bytes.extend_from_slice(&[0x80, 0, 0, 34]);
    bytes.extend_from_slice(&Self::BLOCK_SIZE.to_be_bytes());
    bytes.extend_from_slice(&Self::BLOCK_SIZE.to_be_bytes());
    bytes.extend_from_slice(&[0; 6]);
    bytes.extend_from_slice(&format.to_be_bytes());
    bytes.extend_from_slice(&[0; 16]);

    for (index, block) in samples
      .chunks(usize::from(Self::BLOCK_SIZE) * usize::from(channels))
      .enumerate()
    {
      bytes.extend(Self::frame(index as u32, channels, block));
    }

    bytes
  }

  /// Returns the same file as [`Self::sound`] whose header leaves the length out.
  pub fn sound_without_length(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    let mut bytes: Vec<u8> = Self::sound(rate, channels, samples);

    bytes[21] &= 0xF0;
    bytes[22..26].fill(0);
    bytes
  }

  /// Returns frame `index`, holding each channel's samples as they are.
  fn frame(index: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    let channels: usize = usize::from(channels);
    let last_sample: u16 = (samples.len() / channels - 1) as u16;
    let number: char = char::from_u32(index).expect("a fixture has few frames");
    // Sync code, the block size in 16 bits after the number, the rate of the header, the channels and 16 bits a sample.
    let mut bytes: Vec<u8> = vec![0xFF, 0xF8, 0x70, ((channels - 1) << 4) as u8 | 0x08];

    // A frame's number is coded as UTF-8 codes a character.
    bytes.extend_from_slice(number.encode_utf8(&mut [0; 4]).as_bytes());
    bytes.extend_from_slice(&last_sample.to_be_bytes());
    bytes.push(Self::checksum(&bytes, 8, 0x07) as u8);

    for channel in 0..channels {
      // A subframe of plain samples.
      bytes.push(0x02);

      for sample in samples.iter().skip(channel).step_by(channels) {
        bytes.extend_from_slice(&sample.to_be_bytes());
      }
    }

    bytes.extend_from_slice(&Self::checksum(&bytes, 16, 0x8005).to_be_bytes());
    bytes
  }

  /// Returns the CRC of `bytes` in `width` bits by `polynomial`.
  fn checksum(bytes: &[u8], width: u32, polynomial: u16) -> u16 {
    let top: u16 = 1 << (width - 1);
    let mask: u16 = u16::MAX >> (16 - width);

    bytes.iter().fold(0, |checksum, byte| {
      (0..8).fold(checksum ^ (u16::from(*byte) << (width - 8)), |checksum, _| {
        ((checksum << 1) ^ if checksum & top == 0 { 0 } else { polynomial }) & mask
      })
    })
  }
}
