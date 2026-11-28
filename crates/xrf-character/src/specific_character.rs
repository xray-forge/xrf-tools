use xrf_xml::XmlElementSpan;

use crate::character_range::CharacterRange;
use crate::character_text::CharacterText;

/// A specific character: who an NPC is, what it looks like, and the dialogs it offers.
///
/// Read the way `CSpecificCharacter::load_shared` reads one, after its includes are spliced in: shipped characters take
/// most of their dialogs from `#include "gameplay\character_dialogs.xml"`, and Anomaly's their class, community, rank
/// and reputation from a shared part under `gameplay\profiles`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpecificCharacter {
  id: String,
  logical_path: String,
  class: Option<String>,
  community: Option<String>,
  visual: Option<String>,
  rank: Option<CharacterRange>,
  reputation: Option<CharacterRange>,
  start_dialog: Option<String>,
  actor_dialogs: Vec<String>,
  is_random: bool,
  is_team_default: bool,
}

impl SpecificCharacter {
  /// The element a character description declares each character with.
  pub(crate) const ELEMENT: &'static str = "specific_character";
  const ID_ATTRIBUTE: &'static str = "id";
  const CLASS_ELEMENT: &'static str = "class";
  const COMMUNITY_ELEMENT: &'static str = "community";
  const VISUAL_ELEMENT: &'static str = "visual";
  const RANK_ELEMENT: &'static str = "rank";
  const REPUTATION_ELEMENT: &'static str = "reputation";
  const START_DIALOG_ELEMENT: &'static str = "start_dialog";
  const ACTOR_DIALOG_ELEMENT: &'static str = "actor_dialog";
  const NO_RANDOM_ATTRIBUTE: &'static str = "no_random";
  const TEAM_DEFAULT_ATTRIBUTE: &'static str = "team_default";

  /// Read one `specific_character` of the file at a logical path, or `None` for one with no id or an empty one, which
  /// the engine skips.
  pub(crate) fn read(element: &XmlElementSpan, logical_path: &str) -> Option<Self> {
    let id: &str = element.attribute(Self::ID_ATTRIBUTE).filter(|id| !id.is_empty())?;

    Some(Self {
      id: id.to_owned(),
      logical_path: logical_path.to_owned(),
      // The engine reads index 0 once per declared class, so only the first one ever counts.
      class: CharacterText::first(element, Self::CLASS_ELEMENT).map(|class| class.to_lowercase()),
      community: CharacterText::first(element, Self::COMMUNITY_ELEMENT).map(|community| community.to_lowercase()),
      visual: CharacterText::first(element, Self::VISUAL_ELEMENT),
      rank: CharacterRange::read(element, Self::RANK_ELEMENT),
      reputation: CharacterRange::read(element, Self::REPUTATION_ELEMENT),
      // A shared include declares `hello_dialog` too, and the first declaration is the one the engine reads.
      start_dialog: CharacterText::first(element, Self::START_DIALOG_ELEMENT),
      actor_dialogs: CharacterText::all(element, Self::ACTOR_DIALOG_ELEMENT),
      is_random: !Self::is_flag_set(element, Self::NO_RANDOM_ATTRIBUTE),
      is_team_default: Self::is_flag_set(element, Self::TEAM_DEFAULT_ATTRIBUTE),
    })
  }

  /// Whether a flag attribute reads as `1`, the only value the engine takes as set.
  fn is_flag_set(element: &XmlElementSpan, attribute: &str) -> bool {
    element
      .attribute(attribute)
      .is_some_and(|value| xrf_utils::read_engine_integer(value) == 1)
  }

  /// The id `specific_character()` answers for an NPC that is this character.
  pub fn get_id(&self) -> &str {
    &self.id
  }

  /// The logical path of the file declaring the character, the one including it where it sits in an included part.
  pub fn get_logical_path(&self) -> &str {
    &self.logical_path
  }

  /// The class a profile picks the character by, lowercased as the engine stores it.
  pub fn get_class(&self) -> Option<&str> {
    self.class.as_deref()
  }

  /// The community an NPC of the character joins when its spawn names none, lowercased as the engine stores it.
  pub fn get_community(&self) -> Option<&str> {
    self.community.as_deref()
  }

  /// The model an NPC of the character is drawn with, as written: a path under `meshes`, which Anomaly writes without
  /// its `.ogf`. `None` leaves the NPC's own section visual.
  pub fn get_visual(&self) -> Option<&str> {
    self.visual.as_deref()
  }

  /// The rank an NPC of the character takes, drawn from a range when its spawn states none.
  pub fn get_rank(&self) -> Option<CharacterRange> {
    self.rank
  }

  /// The reputation an NPC of the character takes, drawn from a range when its spawn states none.
  pub fn get_reputation(&self) -> Option<CharacterRange> {
    self.reputation
  }

  /// The dialog the character opens a talk with, saying its phrase `0`, until a script sets another.
  pub fn get_start_dialog(&self) -> Option<&str> {
    self.start_dialog.as_deref()
  }

  /// Dialogs the actor may open with the character, in declaration order.
  pub fn get_actor_dialogs(&self) -> &[String] {
    &self.actor_dialogs
  }

  /// Whether a profile naming only a class may pick the character, which `no_random` turns off.
  pub fn is_random(&self) -> bool {
    self.is_random
  }

  /// Whether `team_default` marks the character as one a profile of its class falls back to. A profile picking by
  /// class needs at least one, or the engine asserts when it spawns an NPC of it.
  pub fn is_team_default(&self) -> bool {
    self.is_team_default
  }
}
