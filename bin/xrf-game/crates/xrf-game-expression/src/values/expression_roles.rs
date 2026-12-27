use xrf_game_objects::ObjectId;

use crate::operand::expression_role::ExpressionRole;

/// Entities by their role in one evaluation. A role is `None` where nobody has it, as after a death without a killer.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ExpressionRoles {
  pub subject: Option<ObjectId>,
  pub killer: Option<ObjectId>,
  pub attacker: Option<ObjectId>,
  pub item: Option<ObjectId>,
  pub volume: Option<ObjectId>,
}

impl ExpressionRoles {
  pub fn get(&self, role: ExpressionRole) -> Option<ObjectId> {
    match role {
      ExpressionRole::Subject => self.subject,
      ExpressionRole::Killer => self.killer,
      ExpressionRole::Attacker => self.attacker,
      ExpressionRole::Item => self.item,
      ExpressionRole::Volume => self.volume,
    }
  }

  /// Gives `role` to `entity`.
  pub fn set(&mut self, role: ExpressionRole, entity: ObjectId) {
    let place: &mut Option<ObjectId> = match role {
      ExpressionRole::Subject => &mut self.subject,
      ExpressionRole::Killer => &mut self.killer,
      ExpressionRole::Attacker => &mut self.attacker,
      ExpressionRole::Item => &mut self.item,
      ExpressionRole::Volume => &mut self.volume,
    };

    *place = Some(entity);
  }

  /// Returns each role that an entity has, with the entity.
  pub fn iter(&self) -> impl Iterator<Item = (ExpressionRole, ObjectId)> {
    ExpressionRole::LIST
      .into_iter()
      .filter_map(|role| Some((role, self.get(role)?)))
  }
}
