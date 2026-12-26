use crate::creature::creature_health_text::CreatureHealthText;
use crate::import::definition_text::DefinitionText;

/// A health and the creatures alike in it.
#[derive(Clone, Debug)]
pub(crate) struct CreatureHealthGroup<'a> {
  pub(crate) health: CreatureHealthText,
  /// The section of its first creature.
  pub(crate) first: &'a str,
  /// The `damage` section its first creature names.
  pub(crate) damage: Option<&'a str>,
  /// How many creatures have it.
  pub(crate) creatures: usize,
}

impl CreatureHealthGroup<'_> {
  /// Returns the name its `damage` section gives it, less the section's `m_` and `_damage`; `None` for one of another
  /// form.
  pub(crate) fn get_shared_name(&self) -> Option<String> {
    let name: &str = self.damage?.strip_suffix("_damage")?;

    Some(DefinitionText::get_name(name.strip_prefix("m_").unwrap_or(name)))
  }
}
