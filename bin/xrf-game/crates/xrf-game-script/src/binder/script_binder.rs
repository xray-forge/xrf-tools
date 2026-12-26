use xrf_game_archive::Archived;

/// Script binder of an object (`object_binder`): the class a script bound to it and the bytes of its last save.
///
/// The binder's `save` writes the bytes and its `load` reads them. A digest reads the kept bytes and never calls
/// `save`, so it cannot affect scripts.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct ScriptBinder {
  /// Name of the binder class in the script module.
  pub class: String,
  /// Bytes the binder's `save` wrote (`net_save_relevant` objects only), empty until it saves.
  #[archived(bytes)]
  pub saved: Vec<u8>,
}
