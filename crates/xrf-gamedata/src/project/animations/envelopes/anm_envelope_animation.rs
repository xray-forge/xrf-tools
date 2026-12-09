use xrf_animation_envelope::AnimationChannel;
use xrf_anm::AnmFile;
use xrf_error::XrfResult;
use xrf_report::Finding;
use xrf_vfs::XrayAssetType;

use crate::project::animations::envelopes::envelope_animation::EnvelopeAnimation;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;

impl EnvelopeAnimation for AnmFile {
  const ASSET_TYPE: XrayAssetType = XrayAssetType::Anm;

  const NAME: &'static str = "object motion";

  const PLURAL_NAME: &'static str = "object motions";

  const READ_RULE: GamedataVerificationRule = GamedataVerificationRule::AnimationsObjectMotionRead;

  const ROUND_TRIP_RULE: GamedataVerificationRule = GamedataVerificationRule::AnimationsObjectMotionRoundTrip;

  const KEY_ORDER_RULE: GamedataVerificationRule = GamedataVerificationRule::AnimationsObjectMotionKeyOrder;

  const VALUE_RULE: GamedataVerificationRule = GamedataVerificationRule::AnimationsObjectMotionValue;

  fn read_file(bytes: Vec<u8>) -> XrfResult<Self> {
    Self::read_from_bytes(bytes)
  }

  // The motion chunk alone: `COMotion::LoadMotion` finds that chunk and reads nothing else, so any other a file carries
  // is not written back.
  fn write_file(&self) -> XrfResult<Option<Vec<u8>>> {
    if !Self::WRITABLE_VERSIONS.contains(&self.version) {
      return Ok(None);
    }

    self.write_to_bytes().map(Some)
  }

  fn get_channels(&self) -> Vec<AnimationChannel<'_>> {
    Self::get_channels(self)
  }

  // `CObjectAnimator` plays whatever finite transform a motion evaluates to.
  fn find_playback_refusals(&self, _: &str) -> Vec<Finding> {
    Vec::new()
  }
}
