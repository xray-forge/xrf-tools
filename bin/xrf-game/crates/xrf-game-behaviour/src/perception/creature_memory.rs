use xrf_game_archive::Archived;

use crate::perception::stimulus::Stimulus;

/// What a creature remembers of those it met: one stimulus a subject and sense, the oldest first.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct CreatureMemory {
  pub stimuli: Vec<Stimulus>,
}

impl CreatureMemory {
  /// Remembers `stimulus`, no older than any remembered, in place of what its subject left by the same sense, unless
  /// that is of the same tick and no weaker. Senses sharing a cap (`Sense::shares_cap`) and holding `cap` stimuli,
  /// `cap` at least one, lose their oldest to a new one.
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
      let mut sharing = (0..self.stimuli.len()).filter(|index| self.stimuli[*index].sense.shares_cap(stimulus.sense));
      let oldest: Option<usize> = sharing.next();

      if let Some(oldest) = oldest
        && sharing.count() + 1 >= cap
      {
        self.stimuli.remove(oldest);
      }
    }

    self.stimuli.push(stimulus);
  }
}
