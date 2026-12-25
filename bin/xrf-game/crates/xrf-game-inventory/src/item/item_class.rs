use xrf_game_definition::{DefinitionValue, DefinitionValueType};
use xrf_spawn::{AlifeClass, ClsId};
use xrf_text::EditDistance;

/// The class of the objects made of an item, written by its X-Ray name such as `WP_AK74`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ItemClass(ClsId);

impl ItemClass {
  pub(crate) fn new(class: ClsId) -> Self {
    Self(class)
  }

  pub fn get(&self) -> &ClsId {
    &self.0
  }

  pub(crate) fn get_alife_class(&self) -> AlifeClass {
    AlifeClass::from_cls_id(&self.0)
  }

  /// Every class that makes an inventory item.
  fn list() -> impl Iterator<Item = ClsId> {
    ClsId::all().filter(|class| AlifeClass::from_cls_id(class).is_inventory_item())
  }
}

impl DefinitionValue for ItemClass {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Text
  }

  /// Reads a class by its own name alone, never by another spelling X-Ray's configs know it by.
  fn parse(text: &str) -> Result<Self, String> {
    if let Some(class) = Self::list().find(|class| class.get_class_name() == text) {
      return Ok(Self(class));
    }

    let names: Vec<String> = Self::list().map(|class| String::from(class.get_class_name())).collect();
    // Another spelling names its class outright, which no edit distance would find.
    let closest: Option<String> = ClsId::from_class_name(text)
      .map(|class| String::from(class.get_class_name()))
      .filter(|name| names.contains(name))
      .or_else(|| EditDistance::find_closest(text, names.iter().map(String::as_str)).map(String::from));

    Err(match closest {
      Some(closest) => format!("'{text}' is no class of item; did you mean '{closest}'?"),
      None => format!("'{text}' is no class of item"),
    })
  }
}
