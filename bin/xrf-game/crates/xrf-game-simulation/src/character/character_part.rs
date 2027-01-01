use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::{ObjectId, ObjectRegistry, ObjectTrader};
use xrf_game_relations::FactionKind;

/// Who a placed actor or stalker is, where its section in `system.ltx` does not say so.
#[derive(Clone, Debug, Default, Definition, Eq, PartialEq)]
pub struct CharacterPart {
  /// Profile its character is picked from.
  pub profile: Option<String>,
  /// Character it is, in place of one picked from its profile.
  pub id: Option<String>,
  /// Faction it belongs to, in place of its character's.
  pub faction: Option<DefinitionReference<FactionKind>>,
  /// Rank, in place of its character's.
  pub rank: Option<i32>,
  /// Reputation, in place of its character's.
  pub reputation: Option<i32>,
}

impl CharacterPart {
  /// Changes the trader row of object `id` by what the part gives. An object without that row is left as it is, and the
  /// faction, which no row has, is for the caller to set.
  pub fn apply(&self, objects: &mut ObjectRegistry, id: ObjectId) {
    let Some(trader) = objects.get_traders().get(id).cloned() else {
      return;
    };

    objects.set_trader(
      id,
      ObjectTrader {
        profile: self.profile.clone().unwrap_or(trader.profile),
        character: self.id.clone().or(trader.character),
        rank: self.rank.or(trader.rank),
        reputation: self.reputation.or(trader.reputation),
        ..trader
      },
    );
  }
}
