use crate::input::XrayInputRecord;
use crate::search::XraySearchKey;

/// A record a search adds to, and the key each input it records is filed under.
#[derive(Clone, Debug)]
pub(crate) struct XraySearchRecording {
  pub(crate) record: XrayInputRecord,
  pub(crate) key: XraySearchKey,
}
