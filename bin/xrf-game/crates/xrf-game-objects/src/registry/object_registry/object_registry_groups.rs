use crate::id::id_map::IdMap;
use crate::id::object_id::ObjectId;
use crate::record::object_group::ObjectGroup;
use crate::record::object_member::ObjectMember;
use crate::registry::object_registry::ObjectRegistry;

impl ObjectRegistry {
  /// Returns the squads table.
  pub fn get_groups(&self) -> &IdMap<ObjectGroup> {
    &self.groups
  }

  /// Returns the members table, naming each member's squad.
  pub fn get_members(&self) -> &IdMap<ObjectMember> {
    &self.members
  }

  /// Returns the members of squad `id`, commander first; empty when not a squad.
  pub fn get_group_members(&self, id: ObjectId) -> &[ObjectId] {
    self.groups.get(id).map_or(&[], |group| group.members.as_slice())
  }

  /// Makes `id` a squad assigned to `smart`, keeping existing members; `false` when unknown.
  pub fn form_group(&mut self, id: ObjectId, smart: Option<ObjectId>) -> bool {
    if !self.records.contains(id) {
      return false;
    }

    match self.groups.get_mut(id) {
      Some(group) => group.smart = smart,
      None => {
        self.groups.insert(
          id,
          ObjectGroup {
            members: Vec::new(),
            smart,
          },
        );
      }
    }

    true
  }

  /// Adds `member` last to squad `group` (`register_member`), leaving any previous squad; creates the squad row when
  /// missing.
  ///
  /// Returns `false`, changing nothing, when either is unknown or they are the same.
  pub fn join_group(&mut self, group: ObjectId, member: ObjectId) -> bool {
    if group == member || !self.records.contains(group) || !self.records.contains(member) {
      return false;
    }

    self.leave_group(member);

    match self.groups.get_mut(group) {
      Some(row) => row.members.push(member),
      None => {
        self.groups.insert(
          group,
          ObjectGroup {
            members: vec![member],
            smart: None,
          },
        );
      }
    }

    self.members.insert(member, ObjectMember { group });

    true
  }

  /// Removes `member` from its squad (`unregister_member`) and returns the squad; `None` for an object in none.
  ///
  /// The member after a commander that leaves is the new one. A squad stays when its last member leaves.
  pub fn leave_group(&mut self, member: ObjectId) -> Option<ObjectId> {
    let ObjectMember { group } = self.members.remove(member)?;

    if let Some(row) = self.groups.get_mut(group) {
      row.members.retain(|id| *id != member);
    }

    Some(group)
  }

  /// Returns the squad whose first member is `id`, which stands where `id` does (`register_member`).
  pub fn find_led_group(&self, id: ObjectId) -> Option<ObjectId> {
    let group: ObjectId = self.members.get(id)?.group;

    (self.get_group_members(group).first() == Some(&id)).then_some(group)
  }
}
