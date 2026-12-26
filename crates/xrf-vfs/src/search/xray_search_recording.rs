use crate::input::XrayInputRecord;
use crate::search::XraySearchKey;

/// Record a search adds to, with the key its inputs are recorded under.
#[derive(Clone, Debug)]
pub(crate) struct XraySearchRecording {
  pub(crate) record: XrayInputRecord,
  pub(crate) key: XraySearchKey,
}
