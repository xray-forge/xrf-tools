use xrf_game_attributes::{AttributeSource, SourcedModifier};
use xrf_game_objects::{ObjectId, ObjectRegistry};

/// Source of the modifiers that items have on a firearm in its holder's hands: those of what is fitted in it, then
/// those of what the holder wears.
///
/// What is fitted in a firearm counts for that one alone, so nothing in the firearms that the holder wears counts, the
/// one in hand included.
#[derive(Clone, Copy)]
pub(crate) struct WeaponGear<'a> {
  /// Modifiers of worn items. A firearm wears what is fitted in it.
  pub(crate) worn: &'a dyn AttributeSource,
  /// Item whose attachments count; `None` for an attack that nothing is fitted to.
  pub(crate) fitted_item: Option<ObjectId>,
}

impl WeaponGear<'_> {
  /// Returns whether `item`, which `holder` carries, is in a firearm.
  fn is_in_firearm(objects: &ObjectRegistry, holder: ObjectId, item: ObjectId) -> bool {
    std::iter::successors(objects.get_parent(item), |parent| objects.get_parent(*parent))
      .take_while(|parent| *parent != holder)
      .any(|parent| objects.get_weapons().get(parent).is_some())
  }
}

impl AttributeSource for WeaponGear<'_> {
  fn visit_modifiers(&self, objects: &ObjectRegistry, holder: ObjectId, visit: &mut dyn FnMut(SourcedModifier)) {
    if let Some(item) = self.fitted_item {
      self.worn.visit_modifiers(objects, item, visit);
    }

    self.worn.visit_modifiers(objects, holder, &mut |sourced| {
      if !Self::is_in_firearm(objects, holder, sourced.source) {
        visit(sourced);
      }
    });
  }
}
