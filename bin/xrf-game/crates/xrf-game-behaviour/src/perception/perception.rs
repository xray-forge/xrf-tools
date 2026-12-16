use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectRecord;

use crate::perception::perception_context::PerceptionContext;
use crate::perception::sense::Sense;
use crate::perception::stimulus::Stimulus;

/// Turns what reached creatures this tick into what they remember: facts alone, with no judgement of who is an enemy.
/// It keeps no state; the memories are the world's.
pub struct Perception;

impl Perception {
  /// Forgets what each of the dead remembered, then has each living online creature but the player remember who struck
  /// it at the tick of `time`, where they stood and the hit's power, whatever health it took. A hit by the creature
  /// itself, as a fall, or by no creature is not remembered (`CHitMemoryManager::add`); one by a striker dead since is.
  pub fn step(
    time: &LoopTime,
    PerceptionContext {
      configs,
      objects,
      player,
      hits,
      dead,
      memories,
    }: PerceptionContext<'_>,
  ) {
    for creature in dead {
      if !objects.is_alive(*creature) {
        memories.remove(*creature);
      }
    }

    for hit in hits {
      let is_remembered: bool = hit.target != player
        && hit.target != hit.owner
        && objects.is_alive(hit.target)
        && objects.is_online(hit.target)
        && objects.get_creatures().contains(hit.owner);

      if !is_remembered {
        continue;
      }

      let (Some(target), Some(striker)): (Option<&ObjectRecord>, Option<&ObjectRecord>) = (
        objects.get_records().get(hit.target),
        objects.get_records().get(hit.owner),
      ) else {
        continue;
      };
      let cap: usize = configs.get(&target.section).hits;

      // Checked before the row is made, so a section remembering no hit holds none.
      if cap == 0 {
        continue;
      }

      memories.get_mut_or_default(hit.target, time.tick).remember(
        Stimulus {
          subject: hit.owner,
          sense: Sense::Hit,
          tick: time.tick,
          position: striker.position,
          strength: hit.power,
        },
        cap,
      );
    }
  }
}
