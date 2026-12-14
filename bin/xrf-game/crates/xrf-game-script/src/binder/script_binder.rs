use xrf_game_archive::Archived;

/// An object's script binder (`object_binder`): the class a script bound to the object, and the bytes its `save`
/// wrote at the last real save, which its `load` reads back. A digest reads the bytes as they stand and never calls
/// `save`, so the digest steers no script.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct ScriptBinder {
  /// The binder class's name, as the script module knows it.
  pub class: String,
  /// What the binder saved (`net_save_relevant` objects' `save`), empty until it saves.
  #[archived(bytes)]
  pub saved: Vec<u8>,
}
