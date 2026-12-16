use xrf_game_archive::Archived;

use crate::perception::stimulus::Stimulus;

/// What a creature remembers of those it met: one stimulus a subject and sense, the oldest first.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct CreatureMemory {
  pub stimuli: Vec<Stimulus>,
}

impl CreatureMemory {
  /// Remembers `stimulus`, no older than any remembered, in place of what its subject left by the same sense, unless
  /// that is of the same tick and no weaker. A sense holding `cap` stimuli, `cap` at least one, loses its oldest to a
  /// new subject's.
  pub(crate) fn remember(&mut self, stimulus: Stimulus, cap: usize) {
    if let Some(index) = self
      .stimuli
      .iter()
      .position(|known| known.subject == stimulus.subject && known.sense == stimulus.sense)
    {
      let known: &Stimulus = &self.stimuli[index];

      if known.tick == stimulus.tick && known.strength >= stimulus.strength {
        return;
      }

      self.stimuli.remove(index);
    } else {
      let mut of_sense = (0..self.stimuli.len()).filter(|index| self.stimuli[*index].sense == stimulus.sense);
      let oldest: Option<usize> = of_sense.next();

      if let Some(oldest) = oldest
        && of_sense.count() + 1 >= cap
      {
        self.stimuli.remove(oldest);
      }
    }

    self.stimuli.push(stimulus);
  }
}
