use xrf_game_config::{Condlist, ConfigReader, ConfigValue};
use xrf_game_expression::Select;

use crate::condlist::condlist_converter::CondlistConverter;
use crate::squad::squad_size::SquadSize;

/// Squad section of `system.ltx` (`squad_descr*.ltx`), read as `sim_squad_scripted:init_squad` and `create_npc` do.
#[derive(Clone, Debug, PartialEq)]
pub struct SquadDescription {
  pub section: String,
  /// Faction, used as the squad's `player_id` (`faction`).
  pub faction: String,
  /// Fixed members, one of each (`npc`).
  pub members: Vec<String>,
  /// Random members (`npc_random`), where a repeated name is drawn more often. `size` is their count (`npc_in_squad`).
  pub random_members: Vec<String>,
  pub size: SquadSize,
  /// Point where members are created (`spawn_point`): `self` for the smart terrain, or the first point of a patrol.
  pub spawn_point: Select<Option<String>>,
  /// Target set by a script (`target_smart`); `None` when the simulation chooses it.
  pub target: Option<Select<Option<String>>>,
  /// Behaviour that weighs targets (`behaviour`), the faction's by default.
  pub behaviour: String,
  /// Whether it always walks (`always_walk`). `always_arrived` treats it as arrived anywhere.
  pub always_walk: bool,
  pub always_arrived: bool,
}

impl SquadDescription {
  /// Reads the squad in `section`. Returns `None` with an issue without a faction or members, or with an invalid size
  /// or condlist.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>, condlists: &mut CondlistConverter<'_>) -> Option<Self> {
    let faction: String = section.require("faction")?;
    let members: Vec<String> = section.read_names("npc");
    let random_members: Vec<String> = section.read_names("npc_random");

    if members.is_empty() && random_members.is_empty() {
      section.push_issue("names no member, neither npc nor npc_random");

      return None;
    }

    let size: SquadSize = Self::read_size(section)?;
    let spawn_point: Condlist = section.read_or_parse("spawn_point", "self")?;
    let spawn_point: Select<Option<String>> = condlists.convert(section, "spawn_point", &spawn_point)?;
    let target: Option<Select<Option<String>>> = match section.get_text("target_smart") {
      Some(text) if !text.is_empty() => {
        let target: Condlist = section.read_or_parse("target_smart", text)?;

        Some(condlists.convert(section, "target_smart", &target)?)
      }
      _ => None,
    };

    Some(Self {
      section: String::from(section.get_name()),
      behaviour: section.read("behaviour").unwrap_or_else(|| faction.clone()),
      faction,
      members,
      random_members,
      size,
      spawn_point,
      target,
      always_walk: section.read_or("always_walk", false),
      always_arrived: section.read_or("always_arrived", false),
    })
  }

  /// Reads `npc_in_squad` as `utils.r_2nums` does, with the default when it is missing. Returns `None` with an issue
  /// when it is invalid or its least exceeds its greatest, where `create_npc` aborts.
  fn read_size(section: &mut ConfigReader<'_, '_>) -> Option<SquadSize> {
    let Some(text) = section.get_text("npc_in_squad") else {
      return Some(SquadSize::default());
    };
    let numbers: Vec<u32> = match ConfigReader::split_names(text)
      .iter()
      .map(|number| u32::parse(number))
      .collect::<Result<_, _>>()
    {
      Ok(numbers) => numbers,
      Err(reason) => {
        section.push_key("npc_in_squad", reason);

        return None;
      }
    };
    let size: SquadSize = match numbers.as_slice() {
      [min] => SquadSize { min: *min, max: *min },
      [min, max, ..] => SquadSize { min: *min, max: *max },
      [] => SquadSize::default(),
    };

    if size.min > size.max {
      section.push_key("npc_in_squad", format!("'{text}' draws more at least than at most"));

      return None;
    }

    Some(size)
  }
}
