/// Work run in a change's turn: delivering its event, or a start deferred until then.
pub(crate) type AssetChangeWork = Box<dyn FnOnce() + Send>;
