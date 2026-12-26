use serde::Serialize;
use xrf_xml::XmlElementSpan;

use crate::character_range::CharacterRange;
use crate::character_text::CharacterText;

/// Specific character: identity, look and dialogs of an NPC. Read as `CSpecificCharacter::load_shared` does, after
/// includes are spliced in.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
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
  supplies: Option<String>,
  is_random: bool,
  is_team_default: bool,
}

impl SpecificCharacter {
  /// Element declaring each character.
  pub(crate) const ELEMENT: &'static str = "specific_character";
  const ID_ATTRIBUTE: &'static str = "id";
  const CLASS_ELEMENT: &'static str = "class";
  const COMMUNITY_ELEMENT: &'static str = "community";
  const VISUAL_ELEMENT: &'static str = "visual";
  const RANK_ELEMENT: &'static str = "rank";
  const REPUTATION_ELEMENT: &'static str = "reputation";
  const START_DIALOG_ELEMENT: &'static str = "start_dialog";
  const ACTOR_DIALOG_ELEMENT: &'static str = "actor_dialog";
  const SUPPLIES_ELEMENT: &'static str = "supplies";
  const NO_RANDOM_ATTRIBUTE: &'static str = "no_random";
  const TEAM_DEFAULT_ATTRIBUTE: &'static str = "team_default";

  /// Reads one `specific_character` element; `None` for a missing or empty id, which the engine skips.
  pub(crate) fn read(element: &XmlElementSpan, logical_path: &str) -> Option<Self> {
    let id: &str = element.find_attribute(Self::ID_ATTRIBUTE).filter(|id| !id.is_empty())?;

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
      // Written with a literal `\n` ending each line, which the engine turns into a line break.
      supplies: CharacterText::first(element, Self::SUPPLIES_ELEMENT).map(|supplies| supplies.replace("\\n", "\n")),
      is_random: !Self::is_flag_set(element, Self::NO_RANDOM_ATTRIBUTE),
      is_team_default: Self::is_flag_set(element, Self::TEAM_DEFAULT_ATTRIBUTE),
    })
  }

  /// Returns whether a flag attribute is `1`, the only value the engine treats as set.
  fn is_flag_set(element: &XmlElementSpan, attribute: &str) -> bool {
    element
      .find_attribute(attribute)
      .is_some_and(|value| xrf_text::read_engine_integer(value) == 1)
  }

  /// Returns the id `specific_character()` reports for an NPC of this character.
  pub fn get_id(&self) -> &str {
    &self.id
  }

  /// Returns the logical path of the declaring file, or of the including file for an included part.
  pub fn get_logical_path(&self) -> &str {
    &self.logical_path
  }

  /// Returns the class profiles pick the character by, lowercased.
  pub fn get_class(&self) -> Option<&str> {
    self.class.as_deref()
  }

  /// Returns the community an NPC joins when its spawn names none, lowercased.
  pub fn get_community(&self) -> Option<&str> {
    self.community.as_deref()
  }

  /// Returns the model path under `meshes` as written, often without `.ogf`; `None` keeps the section's visual.
  pub fn get_visual(&self) -> Option<&str> {
    self.visual.as_deref()
  }

  /// Returns the rank, drawn from the range when the spawn sets none.
  pub fn get_rank(&self) -> Option<CharacterRange> {
    self.rank
  }

  /// Returns the reputation, drawn from the range when the spawn sets none.
  pub fn get_reputation(&self) -> Option<CharacterRange> {
    self.reputation
  }

  /// Returns the dialog that opens a talk until a script sets another.
  pub fn get_start_dialog(&self) -> Option<&str> {
    self.start_dialog.as_deref()
  }

  /// Returns dialogs the actor may open, in declaration order.
  pub fn get_actor_dialogs(&self) -> &[String] {
    &self.actor_dialogs
  }

  /// Returns the LTX text of `[spawn]` and `[spawn_loadout]` sections with the items an NPC is created with
  /// (`SupplySpawn`); `None` when the character declares none.
  pub fn get_supplies(&self) -> Option<&str> {
    self.supplies.as_deref()
  }

  /// Returns whether class profiles may pick the character; `no_random` turns this off.
  pub fn is_random(&self) -> bool {
    self.is_random
  }

  /// Returns whether `team_default` marks the character as its class's fallback. A class profile needs at least one, or
  /// the engine asserts.
  pub fn is_team_default(&self) -> bool {
    self.is_team_default
  }
}
