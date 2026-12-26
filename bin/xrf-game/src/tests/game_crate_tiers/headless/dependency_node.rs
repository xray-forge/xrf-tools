pub(super) struct DependencyNode {
  pub(super) name: String,
  pub(super) dependencies: Vec<String>,
}

impl DependencyNode {
  pub(super) fn fixture(name: &str, dependencies: &[&str]) -> Self {
    Self {
      name: String::from(name),
      dependencies: dependencies.iter().copied().map(String::from).collect(),
    }
  }
}
