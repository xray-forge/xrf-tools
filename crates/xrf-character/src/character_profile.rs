use serde::Serialize;
use xrf_xml::XmlElementSpan;

use crate::character_range::CharacterRange;
use crate::character_text::CharacterText;

/// NPC profile: a pinned specific character, or the class, rank and reputation to pick one by. Read as
/// `CCharacterInfo::load_shared` does.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CharacterProfile {
  id: String,
  logical_path: String,
  specific_character: Option<String>,
  class: Option<String>,
  rank: Option<CharacterRange>,
  reputation: Option<CharacterRange>,
}

impl CharacterProfile {
  /// Element declaring each profile.
  pub(crate) const ELEMENT: &'static str = "character";
  const ID_ATTRIBUTE: &'static str = "id";
  const SPECIFIC_CHARACTER_ELEMENT: &'static str = "specific_character";
  const CLASS_ELEMENT: &'static str = "class";
  const RANK_ELEMENT: &'static str = "rank";
  const REPUTATION_ELEMENT: &'static str = "reputation";

  /// Reads one profile `character` element; `None` for a missing or empty id, which the engine skips.
  pub(crate) fn read(element: &XmlElementSpan, logical_path: &str) -> Option<Self> {
    let id: &str = element.find_attribute(Self::ID_ATTRIBUTE).filter(|id| !id.is_empty())?;

    Some(Self {
      id: id.to_owned(),
      logical_path: logical_path.to_owned(),
      specific_character: CharacterText::first(element, Self::SPECIFIC_CHARACTER_ELEMENT),
      class: CharacterText::first(element, Self::CLASS_ELEMENT).map(|class| class.to_lowercase()),
      rank: CharacterRange::read(element, Self::RANK_ELEMENT),
      reputation: CharacterRange::read(element, Self::REPUTATION_ELEMENT),
    })
  }

  /// Returns the id `profile_name()` reports for an NPC of this profile.
  pub fn get_id(&self) -> &str {
    &self.id
  }

  /// Returns the logical path of the declaring file.
  pub fn get_logical_path(&self) -> &str {
    &self.logical_path
  }

  /// Returns the pinned character, if any.
  pub fn get_specific_character(&self) -> Option<&str> {
    self.specific_character.as_deref()
  }

  /// Returns the class to pick a character from; `None` admits any.
  pub fn get_class(&self) -> Option<&str> {
    self.class.as_deref()
  }

  /// Returns the rank range a picked character must be near; `None` admits any.
  pub fn get_rank(&self) -> Option<CharacterRange> {
    self.rank
  }

  /// Returns the reputation range a picked character must be near; `None` admits any.
  pub fn get_reputation(&self) -> Option<CharacterRange> {
    self.reputation
  }
}
