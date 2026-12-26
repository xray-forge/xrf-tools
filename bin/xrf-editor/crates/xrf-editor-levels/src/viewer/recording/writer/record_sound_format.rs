/// Sound format of a recording: the device's sample rate, and one or two channels.
///
/// Rates other than 44.1 and 48 kHz are resampled to 48 kHz for AAC, which needs two channels.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RecordSoundFormat {
  pub rate: u32,
  pub channels: u16,
}
