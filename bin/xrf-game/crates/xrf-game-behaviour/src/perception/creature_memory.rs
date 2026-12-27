use xrf_game_serialization::StateSerialize;

use crate::perception::stimulus::Stimulus;

/// Memory of a creature: one stimulus for each subject and sense, the oldest first.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct CreatureMemory {
  pub stimuli: Vec<Stimulus>,
}

impl CreatureMemory {
  /// Remembers `stimulus`, which must be no older than any remembered.
  ///
  /// It replaces the stimulus of the same subject and sense, unless that one is of the same tick and at least as
  /// strong. A new one drops the oldest among the senses that share its cap (`Sense::shares_cap`) once they hold `cap`
  /// stimuli. `cap` is at least one.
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
