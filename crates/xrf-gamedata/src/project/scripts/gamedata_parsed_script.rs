use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_lua::XrayLuaScript;

/// Runtime script with its logical path and its parse result.
pub(crate) struct GamedataParsedScript {
  pub(crate) path: String,
  /// Outer error: the script did not read. Inner error: LuaJIT's parser rejects it. The scripts check reports both.
  pub(crate) parse: XrfResult<Arc<XrfResult<XrayLuaScript>>>,
}

impl GamedataParsedScript {
  /// Returns the script, or `None` when it did not read or parse.
  pub(crate) fn get_script(&self) -> Option<&XrayLuaScript> {
    self.parse.as_ref().ok()?.as_ref().as_ref().ok()
  }
}
