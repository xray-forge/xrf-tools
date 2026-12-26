use crate::output::device::audio_output_choice::AudioOutputChoice;

/// Request from the output's owner to its thread.
#[derive(Debug)]
pub(crate) enum OutputRequest {
  Choose(AudioOutputChoice),
  Close,
}
