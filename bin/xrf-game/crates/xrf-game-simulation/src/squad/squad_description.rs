use xrf_game_config::{Condlist, ConfigReader, ConfigValue};

use crate::squad::squad_size::SquadSize;

/// Squad section of `system.ltx` (`squad_descr*.ltx`), as `sim_squad_scripted:init_squad` and `create_npc` read it:
/// faction, members, spawn point and script target.
#[derive(Clone, Debug, PartialEq)]
pub struct SquadDescription {
  pub section: String,
  /// Faction, the squad's `player_id` (`faction`).
  pub faction: String,
  /// Fixed members, one of each (`npc`).
  pub members: Vec<String>,
  /// Random member pool, repeats weighting draws (`npc_random`); `size` is the count (`npc_in_squad`).
  pub random_members: Vec<String>,
  pub size: SquadSize,
  /// Member spawn point: `self` for the smart terrain, or a patrol's first point (`spawn_point`).
  pub spawn_point: Condlist,
  /// Script-assigned target (`target_smart`); `None` when the simulation steers it.
  pub target: Option<Condlist>,
  /// Target weighting behaviour (`behaviour`), defaulting to its faction's.
  pub behaviour: String,
  /// Whether it always walks (`always_walk`); `always_arrived` counts it as arrived anywhere.
  pub always_walk: bool,
  pub always_arrived: bool,
}

impl SquadDescription {
  /// Reads the squad in `section`; `None` with an issue without faction or members, or with an invalid size or
  /// condlist.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Option<Self> {
    let faction: String = section.require("faction")?;
    let members: Vec<String> = section.read_names("npc");
    let random_members: Vec<String> = section.read_names("npc_random");

    if members.is_empty() && random_members.is_empty() {
      section.push_issue("names no member, neither npc nor npc_random");

      return None;
    }

    let size: SquadSize = Self::read_size(section)?;
    let spawn_point: Condlist = section.read_or_parse("spawn_point", "self")?;
    let target: Option<Condlist> = match section.get_text("target_smart") {
      Some(text) if !text.is_empty() => Some(section.read_or_parse("target_smart", text)?),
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

  /// Reads `npc_in_squad` as `utils.r_2nums` does, defaulting when missing; `None` with an issue when invalid or min
  /// exceeds max, where `create_npc` aborts.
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
