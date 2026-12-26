use std::sync::Arc;

use xrf_game_contract::Hit;
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_random::RandomAddress;

use crate::reaction::creature_stagger_definition::CreatureStaggerDefinition;
use crate::reaction::stagger::Stagger;
use crate::reaction::stagger_context::StaggerContext;

/// Has creatures stagger once hits wore them down, as `CCustomMonster::update_critical_wounded` counts them: each hit
/// adds its power, time takes some off, and past its threshold the creature stops for a motion told by the
/// bone struck. One that staggers already, or is off its feet, is not worn further.
#[derive(Clone, Copy, Debug)]
pub struct Staggers;

impl Staggers {
  /// Draw domain of which of a bone's motions a creature staggers by.
  const MOTION_DOMAIN: u64 = RandomAddress::domain("stagger.motion");

  /// The bone a hit on none, as a blast's or a bite's, is taken as striking.
  const BODY_BONE: &'static str = "bip01_spine";

  /// Most motions looked for with a bone's name.
  const MOST_MOTIONS: usize = 4;

  /// Wears down the living the context's hits struck, and has those worn past their threshold or asked stagger.
  pub fn step(time: &LoopTime, mut context: StaggerContext<'_>) {
    let hits: &[Hit] = context.hits;

    for hit in hits {
      let bone: &str = hit.bone.as_deref().unwrap_or(Self::BODY_BONE);

      Self::wear(time, &mut context, hit.target, bone, hit.power);
    }

    for id in context.asked {
      Self::wear(time, &mut context, *id, Self::BODY_BONE, f32::INFINITY);
    }
  }

  /// Adds a hit of `power` on `bone` to what wore creature `id` down.
  fn wear(time: &LoopTime, context: &mut StaggerContext<'_>, id: ObjectId, bone: &str, power: f32) {
    let Some(definition) = context
      .objects
      .get_records()
      .get(id)
      .and_then(|record| context.definitions.get(&record.section))
    else {
      return;
    };
    let is_open: bool = context.objects.is_alive(id)
      && (context.is_standing)(id)
      && context
        .staggers
        .get(id)
        .is_none_or(|stagger| stagger.find_motion(time.tick).is_none());

    if !is_open {
      return;
    }

    let worn: f32 = context
      .staggers
      .get(id)
      .map_or(0.0, |stagger| stagger.find_worn(time, definition.recovery));
    let worn: f32 = (worn + power).min(definition.threshold);
    let mut stagger: Stagger = Stagger {
      worn,
      worn_at: time.tick,
      ..Stagger::default()
    };

    if worn >= definition.threshold {
      stagger.worn = 0.0;

      if let Some((motion, seconds)) = Self::choose_motion(time, context, id, definition, bone) {
        stagger.motion = Some(motion);
        stagger.until = time.tick + (seconds / time.step.as_secs_f32()).ceil() as u64;
      }
    }

    context.staggers.insert(id, stagger, time.tick);
  }

  /// Returns one of the motions creature `id` staggers by struck on `bone`, drawn evenly, and the seconds it takes;
  /// `None` for a bone that has none.
  fn choose_motion(
    time: &LoopTime,
    context: &mut StaggerContext<'_>,
    id: ObjectId,
    definition: &CreatureStaggerDefinition,
    bone: &str,
  ) -> Option<(Arc<str>, f32)> {
    let name: &str = definition.find_motion(bone)?;
    let numbered = (0..Self::MOST_MOTIONS).map(|number| format!("{name}{number}"));
    let mut found: Vec<(String, f32)> = [String::from(name)]
      .into_iter()
      .chain(numbered)
      .filter_map(|motion| {
        let seconds: f32 = (context.find_length)(id, &motion)?;

        Some((motion, seconds))
      })
      .collect();

    if found.is_empty() {
      return None;
    }

    let drawn: u64 = context
      .random
      .next(Self::MOTION_DOMAIN, id, time.tick)
      .below(found.len() as u64);
    let (motion, seconds): (String, f32) = found.swap_remove(usize::try_from(drawn).unwrap_or_default());

    Some((Arc::from(motion), seconds))
  }
}
