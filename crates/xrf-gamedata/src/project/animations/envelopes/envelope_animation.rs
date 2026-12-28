use xray_animation_envelope::AnimationChannel;
use xrf_error::XrfResult;
use xrf_report::Finding;
use xrf_vfs::XrayAssetType;

use crate::project::gamedata_verification_rule::GamedataVerificationRule;

/// Format of animation envelopes that the animations check reads, writes back, evaluates and plays as the engine does.
pub(crate) trait EnvelopeAnimation: Sized {
  /// Asset type of the files, used to enumerate them.
  const ASSET_TYPE: XrayAssetType;

  /// Name of one file in a finding.
  const NAME: &'static str;

  /// Name of the files in a summary.
  const PLURAL_NAME: &'static str;

  /// Rule for a file that does not read.
  const READ_RULE: GamedataVerificationRule;

  /// Rule for a file that does not write back to the same bytes.
  const ROUND_TRIP_RULE: GamedataVerificationRule;

  /// Rule for a channel with a key earlier than the one before it.
  const KEY_ORDER_RULE: GamedataVerificationRule;

  /// Rule for a channel that evaluates to a non-finite number.
  const VALUE_RULE: GamedataVerificationRule;

  /// Reads a whole file.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a file of this format.
  fn read_file(bytes: Vec<u8>) -> XrfResult<Self>;

  /// Writes the whole file back, or returns `None` for a version the writer does not support.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer refuses the file's contents.
  fn write_file(&self) -> XrfResult<Option<Vec<u8>>>;

  /// Returns every envelope with its channel's name, in file order.
  fn get_channels(&self) -> Vec<AnimationChannel<'_>>;

  /// Finds what the engine refuses while playing the file at `path`, each under its own rule. A file can have these
  /// faults even when it reads, writes back and evaluates to finite numbers.
  fn find_playback_refusals(&self, path: &str) -> Vec<Finding>;
}
