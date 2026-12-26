use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_game_world::{Online, Store};

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::hearing::heard_sound::HeardSound;
use crate::perception::perception_context::PerceptionContext;
use crate::perception::sense::Sense;
use crate::perception::stimulus::Stimulus;

/// Turns the hits and sounds that reached creatures this tick into memories, without judging who is an enemy.
///
/// It keeps no state; the memories are rows of the world.
pub struct Perception;

impl Perception {
  /// Removes the memories of the dead, then stores for every living online creature except the player who hit it and
  /// whom it heard.
  ///
  /// Every sound is evaluated before any is remembered.
  pub fn step(time: &LoopTime, mut context: PerceptionContext<'_>) {
    for creature in context.dead {
      if !context.objects.is_alive(*creature) {
        context.memories.remove(*creature);
      }
    }

    Self::remember_hits(time.tick, &mut context);

    let heard: Vec<HeardSound<'_>> = Self::hear(time.tick, &mut context);

    Self::remember_heard(&heard, context.memories);
  }

  /// Remembers the attacker and the power of each hit, whatever health it took.
  ///
  /// A hit by the creature itself, such as a fall, or by no creature is not remembered (`CHitMemoryManager::add`). A
  /// hit by an attacker that has died since is.
  fn remember_hits(tick: u64, context: &mut PerceptionContext<'_>) {
    let PerceptionContext {
      definitions,
      objects,
      player,
      hits,
      memories,
      ..
    } = context;

    for hit in *hits {
      let is_remembered: bool = hit.target != *player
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
      let Some(perception) = definitions.get(&target.section) else {
        continue;
      };
      let stimulus: Stimulus = Stimulus {
        subject: hit.owner,
        sense: Sense::Hit,
        tick,
        position: striker.position,
        strength: hit.power,
      };

      Self::remember(hit.target, stimulus, perception.memory.hits, memories);
    }
  }

  /// Remembers `stimulus` for `creature`, up to `cap` stimuli of its sense. A cap of zero creates no row.
  pub(crate) fn remember(
    creature: ObjectId,
    stimulus: Stimulus,
    cap: u16,
    memories: &mut Store<CreatureMemory, Online>,
  ) {
    if cap > 0 {
      memories
        .get_mut_or_default(creature, stimulus.tick)
        .remember(stimulus, usize::from(cap));
    }
  }
}
