use std::sync::Arc;
use std::sync::mpsc::SyncSender;
use std::time::Duration;

use xrf_audio_scene::{AudioGains, AudioSceneConsumer};
use xrf_error::XrfResult;

use crate::acoustics::audio_spatialization::AudioSpatialization;
use crate::control::audio_error::AudioError;
use crate::control::transport::audio_transport::AudioTransport;
use crate::control::transport::audio_transport_command::AudioTransportCommand;
use crate::control::transport::audio_transport_id::AudioTransportId;
use crate::control::transport::audio_transport_state::AudioTransportState;
use crate::mixer::tap::audio_tap::AudioTap;
use crate::scene::host::audio_asset_source::AudioAssetSource;
use crate::scene::host::audio_scene_geometry::AudioSceneGeometry;
use crate::scene::report::audio_scene_report::AudioSceneReport;

/// Request from an [`crate::AudioServer`] to its control thread; the sender waits on one with an `answer`.
pub(crate) enum ControlRequest {
  SetGains(AudioGains),
  OpenTransport {
    id: AudioTransportId,
    transport: Box<AudioTransport>,
  },
  SteerTransport {
    id: AudioTransportId,
    command: AudioTransportCommand,
    answer: SyncSender<XrfResult<()>>,
  },
  DescribeTransport {
    id: AudioTransportId,
    answer: SyncSender<Option<AudioTransportState>>,
  },
  /// Sends the transport's state on the next tick, whether or not it changed.
  ResendTransport(AudioTransportId),
  CloseTransport(AudioTransportId),
  /// Plays a scene from the frames of `consumer`, with sounds from `assets` and walls from `geometry` when the host has
  /// it.
  OpenScene {
    consumer: AudioSceneConsumer,
    assets: Arc<dyn AudioAssetSource>,
    geometry: Option<Arc<dyn AudioSceneGeometry>>,
  },
  /// Places sounds for headphones or speakers from the next tick.
  SetSpatialization(AudioSpatialization),
  /// Reports the host's scene `scene`, or `None` when it is not open.
  DescribeScene {
    scene: u32,
    answer: SyncSender<Option<AudioSceneReport>>,
  },
  /// Taps the mix before the master through a ring holding `length` of it.
  OpenTap {
    length: Duration,
    answer: SyncSender<Result<AudioTap, AudioError>>,
  },
  /// Closes every transport and scene and ends the thread.
  ShutDown,
}
