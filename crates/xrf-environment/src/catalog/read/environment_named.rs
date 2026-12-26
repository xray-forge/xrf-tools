use crate::definition::thunderbolt::ThunderboltCollection;
use crate::section::EnvironmentSection;
use crate::section::key::EnvironmentKey;

/// A definition identified by its section's name and the config it came from, in a list `system.ltx` can add to.
pub(crate) trait EnvironmentNamed {
  fn get_name(&self) -> &str;
  fn get_file(&self) -> &str;
}

impl<K: EnvironmentKey> EnvironmentNamed for EnvironmentSection<K> {
  fn get_name(&self) -> &str {
    &self.name
  }

  fn get_file(&self) -> &str {
    &self.file
  }
}

impl EnvironmentNamed for ThunderboltCollection {
  fn get_name(&self) -> &str {
    &self.name
  }

  fn get_file(&self) -> &str {
    &self.file
  }
}
