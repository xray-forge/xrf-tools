use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_game_world::{Online, Store};

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::hearing::heard_sound::HeardSound;
use crate::perception::perception_context::PerceptionContext;
use crate::perception::sense::Sense;
use crate::perception::stimulus::Stimulus;

/// Turns what reached creatures this tick into what they remember: facts alone, with no judgement of who is an enemy.
/// It keeps no state; the memories are the world's.
pub struct Perception;

impl Perception {
  /// Forgets what each of the dead remembered, then has each living online creature but the player remember who struck
  /// it and whom it heard at the tick of `time`, and where they stood. What it heard is worked out whole before any of
  /// it is remembered.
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

  /// Has each creature struck remember its striker and the hit's power, whatever health it took. A hit by the creature
  /// itself, as a fall, or by no creature is not remembered (`CHitMemoryManager::add`); one by a striker dead since is.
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

  /// Has `creature` remember `stimulus`, up to `cap` of its sense. A creature remembering none by it gets no row.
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
