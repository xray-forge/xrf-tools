use xrf_xml::XmlElementSpan;

use crate::character_range::CharacterRange;
use crate::character_text::CharacterText;

/// An NPC profile: the specific character an NPC is spawned as, or the class, rank and reputation one is picked by.
///
/// Read the way `CCharacterInfo::load_shared` reads one. A pinned character makes the rest irrelevant, and the engine
/// reads them only for a profile pinning none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CharacterProfile {
  id: String,
  logical_path: String,
  specific_character: Option<String>,
  class: Option<String>,
  rank: Option<CharacterRange>,
  reputation: Option<CharacterRange>,
}

impl CharacterProfile {
  /// The element a profile list declares each profile with.
  pub(crate) const ELEMENT: &'static str = "character";
  const ID_ATTRIBUTE: &'static str = "id";
  const SPECIFIC_CHARACTER_ELEMENT: &'static str = "specific_character";
  const CLASS_ELEMENT: &'static str = "class";
  const RANK_ELEMENT: &'static str = "rank";
  const REPUTATION_ELEMENT: &'static str = "reputation";

  /// Read one profile `character` of the file at a logical path, or `None` for one with no id or an empty one, which
  /// the engine skips.
  pub(crate) fn read(element: &XmlElementSpan, logical_path: &str) -> Option<Self> {
    let id: &str = element.attribute(Self::ID_ATTRIBUTE).filter(|id| !id.is_empty())?;

    Some(Self {
      id: id.to_owned(),
      logical_path: logical_path.to_owned(),
      specific_character: CharacterText::first(element, Self::SPECIFIC_CHARACTER_ELEMENT),
      class: CharacterText::first(element, Self::CLASS_ELEMENT).map(|class| class.to_lowercase()),
      rank: CharacterRange::read(element, Self::RANK_ELEMENT),
      reputation: CharacterRange::read(element, Self::REPUTATION_ELEMENT),
    })
  }

  /// The id `profile_name()` answers for an NPC spawned with this profile.
  pub fn get_id(&self) -> &str {
    &self.id
  }

  /// The logical path of the file declaring the profile.
  pub fn get_logical_path(&self) -> &str {
    &self.logical_path
  }

  /// The character every NPC of this profile is, when the profile pins one.
  pub fn get_specific_character(&self) -> Option<&str> {
    self.specific_character.as_deref()
  }

  /// The class a character is picked from otherwise. `None` admits every character a profile may pick.
  pub fn get_class(&self) -> Option<&str> {
    self.class.as_deref()
  }

  /// The rank a picked character's has to lie near, drawn once from a range. `None` admits any rank.
  pub fn get_rank(&self) -> Option<CharacterRange> {
    self.rank
  }

  /// The reputation a picked character's has to lie near, drawn once from a range. `None` admits any reputation.
  pub fn get_reputation(&self) -> Option<CharacterRange> {
    self.reputation
  }
}
