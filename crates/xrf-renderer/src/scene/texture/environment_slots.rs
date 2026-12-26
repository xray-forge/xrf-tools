use xrf_collections::HashSet;

/// Environment cubes named by the scenes' surfaces, by slot, loaded as weather textures. A slot no scene samples is
/// freed for the next cube.
#[derive(Default)]
pub(crate) struct EnvironmentSlots {
  /// Cube of each slot from the second on; empty when freed.
  references: Vec<String>,
  /// Counter of changes to `references`, so a view knows to bind them again.
  generation: u64,
}

impl EnvironmentSlots {
  /// Number of slots, including the first, which means no cube.
  pub(crate) const COUNT: u32 = 16;

  /// Returns the slot of a cube reference, or `0` for an empty reference or when every slot is taken.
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

  /// Returns the requested cubes, by slot from the second; a freed slot is empty.
  pub(crate) fn list(&self) -> &[String] {
    &self.references
  }

  /// Returns the cube of a slot, or `None` for the first slot or a freed one.
  pub(crate) fn get(&self, slot: u32) -> Option<&str> {
    let reference: &String = self.references.get((slot as usize).checked_sub(1)?)?;

    (!reference.is_empty()).then_some(reference.as_str())
  }

  pub(crate) fn get_generation(&self) -> u64 {
    self.generation
  }

  /// Frees every slot no scene samples.
  pub(crate) fn retain(&mut self, sampled: &HashSet<u32>) {
    for (index, reference) in self.references.iter_mut().enumerate() {
      if !reference.is_empty() && !sampled.contains(&(index as u32 + 1)) {
        reference.clear();
        self.generation += 1;
      }
    }
  }
}
