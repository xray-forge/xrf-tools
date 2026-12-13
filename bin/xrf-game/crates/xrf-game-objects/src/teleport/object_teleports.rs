use crate::teleport::teleport_kind::TeleportKind;

/// An object's teleports since its creation or insertion (`ObjectRegistry::get_teleports`): how many, and how many of
/// them were cuts. Two readings of one object, however far apart, tell the strongest teleport between them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectTeleports {
  pub count: u64,
  pub cuts: u64,
}

impl ObjectTeleports {
  /// Returns the strongest teleport between `before` and this reading: a cut when a cut was counted between them, a
  /// snap when only snaps were, `None` when the object only moved. Any difference counts, so a reading of a state
  /// loaded in place of a later one still tells a teleport.
  pub fn find_kind_since(&self, before: &Self) -> Option<TeleportKind> {
    if self.cuts != before.cuts {
      Some(TeleportKind::Cut)
    } else if self.count != before.count {
      Some(TeleportKind::Snap)
    } else {
      None
    }
  }
}
