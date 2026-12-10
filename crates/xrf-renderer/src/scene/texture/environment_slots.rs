use xrf_collections::HashSet;

/// The cubes the scenes' surfaces name as their environment, by slot, each loaded as weather textures are. A slot no
/// scene samples any more is freed and given to the next cube asked for.
#[derive(Default)]
pub(crate) struct EnvironmentSlots {
  /// Each slot's cube past the first slot's, in turn, empty where freed.
  references: Vec<String>,
  /// Counts every change of `references`, so a view knows to bind them again.
  generation: u64,
}

impl EnvironmentSlots {
  /// Cubes the surfaces may mix toward at once, the first slot standing for none.
  pub(crate) const COUNT: u32 = 16;

  /// The slot a cube reference is sampled from, `0` for none or for one past the slots there are.
  pub(crate) fn request(&mut self, reference: &str) -> u32 {
    if reference.is_empty() {
      return 0;
    }

    if let Some(index) = self.references.iter().position(|it| it == reference) {
      return index as u32 + 1;
    }

    let index: usize = match self.references.iter().position(String::is_empty) {
      Some(index) => index,
      None if self.references.len() as u32 + 1 < Self::COUNT => {
        self.references.push(String::new());
        self.references.len() - 1
      }
      None => {
        log::warn!(
          "Environment '{reference}' exceeds the {} the renderer binds at once",
          Self::COUNT
        );

        return 0;
      }
    };

    self.references[index] = reference.to_owned();
    self.generation += 1;

    index as u32 + 1
  }

  /// The cubes asked for, by slot from the second; a freed slot is empty.
  pub(crate) fn list(&self) -> &[String] {
    &self.references
  }

  /// The cube a slot is sampled from, or `None` for the first slot or a freed one.
  pub(crate) fn get(&self, slot: u32) -> Option<&str> {
    let reference: &String = self.references.get((slot as usize).checked_sub(1)?)?;

    (!reference.is_empty()).then_some(reference.as_str())
  }

  pub(crate) fn get_generation(&self) -> u64 {
    self.generation
  }

  /// Frees every slot no scene samples, so the next cubes asked for take their places.
  pub(crate) fn retain(&mut self, sampled: &HashSet<u32>) {
    for (index, reference) in self.references.iter_mut().enumerate() {
      if !reference.is_empty() && !sampled.contains(&(index as u32 + 1)) {
        reference.clear();
        self.generation += 1;
      }
    }
  }
}
