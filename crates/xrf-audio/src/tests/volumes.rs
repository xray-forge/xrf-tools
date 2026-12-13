use xrf_audio_scene::AudioBus;

use crate::control::server::audio_gains::AudioGains;
use crate::control::server::audio_volumes::AudioVolumes;

fn volumes() -> AudioVolumes {
  AudioVolumes {
    master: 0.8,
    music: 0.5,
    ..AudioVolumes::default()
  }
}

#[test]
fn plays_the_background_at_a_share_of_the_master_leaving_the_buses() {
  let foreground: AudioGains = volumes().get_gains();

  assert_eq!(volumes().get_background_gains(0.0).master, 0.0);
  assert_eq!(volumes().get_background_gains(0.5).master, 0.4);
  assert_eq!(volumes().get_background_gains(1.0), foreground);
  assert_eq!(volumes().get_background_gains(0.0).get_bus(AudioBus::Music), 0.5);
}

#[test]
fn holds_a_share_past_its_bounds_and_hears_nan_as_silence() {
  assert_eq!(volumes().get_background_gains(2.0).master, 0.8);
  assert_eq!(volumes().get_background_gains(-1.0).master, 0.0);
  assert_eq!(volumes().get_background_gains(f32::NAN).master, 0.0);
}
