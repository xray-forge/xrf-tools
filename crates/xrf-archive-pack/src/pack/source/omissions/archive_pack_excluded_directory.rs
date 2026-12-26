/// One directory the rules left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchivePackExcludedDirectory {
  pub name: String,
  /// Whether everything below the directory was left out too.
  pub is_recursive: bool,
}
