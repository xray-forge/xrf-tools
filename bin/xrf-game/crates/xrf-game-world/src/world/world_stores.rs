use crate::archive::state_archive::StateArchive;

/// The game's per-object stores grouped by domain, which `GameWorld` holds beside the registry: the composing game
/// names its groups, whose row types live in the crates whose rules write them. Each walks its parts as the world's
/// `archive` does, every field named saved or transient.
pub trait WorldStores {
  /// Walks every store, each named saved or transient.
  fn archive(&self, archive: &mut dyn StateArchive);
}

/// No stores, for a world of the registry alone.
impl WorldStores for () {
  fn archive(&self, _archive: &mut dyn StateArchive) {}
}
