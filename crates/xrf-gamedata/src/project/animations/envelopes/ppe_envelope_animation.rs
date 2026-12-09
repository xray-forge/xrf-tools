use xrf_animation_envelope::AnimationChannel;
use xrf_chunk::ChunkWriter;
use xrf_error::XrfResult;
use xrf_ppe::{PpeFile, PpeRefusedNoiseGranularity};
use xrf_report::Finding;
use xrf_vfs::XrayAssetType;

use crate::project::animations::envelopes::envelope_animation::EnvelopeAnimation;
use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;

impl EnvelopeAnimation for PpeFile {
  const ASSET_TYPE: XrayAssetType = XrayAssetType::Ppe;

  const NAME: &'static str = "post-process effect";

  const PLURAL_NAME: &'static str = "post-process effects";

  const READ_RULE: GamedataVerificationRule = GamedataVerificationRule::AnimationsPostProcessRead;

  const ROUND_TRIP_RULE: GamedataVerificationRule = GamedataVerificationRule::AnimationsPostProcessRoundTrip;

  const KEY_ORDER_RULE: GamedataVerificationRule = GamedataVerificationRule::AnimationsPostProcessKeyOrder;

  const VALUE_RULE: GamedataVerificationRule = GamedataVerificationRule::AnimationsPostProcessValue;

  fn read_file(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_bytes(bytes)
  }

  // Every version this reads is one it writes, and an effect is flat: the writer's buffer is the whole file.
  fn write_file(&self) -> XrfResult<Option<Vec<u8>>> {
    let mut writer: ChunkWriter = ChunkWriter::new();

    self.write(&mut writer)?;

    Ok(Some(writer.buffer))
  }

  fn get_channels(&self) -> Vec<AnimationChannel<'_>> {
    Self::get_channels(self)
  }

  fn find_playback_refusals(&self, path: &str) -> Vec<Finding> {
    self
      .find_refused_noise_granularity()
      .map(|PpeRefusedNoiseGranularity { time, granularity }| {
        GamedataFindingFactory::for_asset(
          GamedataVerificationRule::AnimationsPostProcessNoiseGranularity,
          path,
          format!(
            "Noise granularity reaches {granularity:.3} at time {time:.3}, which the engine refuses at full strength"
          ),
        )
      })
      .into_iter()
      .collect()
  }
}
