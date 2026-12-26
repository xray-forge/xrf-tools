use crate::teleport::teleport_kind::TeleportKind;

/// Teleports of an object since its creation or insertion, and the cuts among them. Two readings tell the strongest
/// teleport between them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectTeleports {
  pub count: u64,
  pub cuts: u64,
}

impl ObjectTeleports {
  /// Returns the strongest teleport between `before` and this reading; `None` when the object only moved.
  ///
  /// Any difference counts, so loading an earlier state is noticed too.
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
