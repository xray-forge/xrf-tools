/// WAV sounds written by hand.
pub struct WaveFixture;

impl WaveFixture {
  /// Returns a 16-bit PCM WAV file of `samples`, interleaved over `channels`.
  pub fn sound(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
    let data_length: u32 = (samples.len() * 2) as u32;
    let block_align: u16 = channels * 2;
    let mut bytes: Vec<u8> = Vec::with_capacity(44 + samples.len() * 2);

    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_length).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * u32::from(block_align)).to_le_bytes());
    bytes.extend_from_slice(&block_align.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_length.to_le_bytes());

    for sample in samples {
      bytes.extend_from_slice(&sample.to_le_bytes());
    }

    bytes
  }
}
