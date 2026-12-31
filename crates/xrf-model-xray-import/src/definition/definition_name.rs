use xray_skeleton::SkeletonPart;
use xrf_collections::{HashMap, HashSet};
use xrf_model_definition::ModelName;
use xrf_vfs::XrayLogicalPath;

use crate::model_place::ModelPlace;

/// Names in definitions, which allow only lowercase letters, digits, `_` and `-`.
pub(crate) struct DefinitionName;

impl DefinitionName {
  /// Names the definitions of the source or the written file at `path`: its place without the directory of all models
  /// and the extension, with dots between directories.
  pub(crate) fn of_file(path: &XrayLogicalPath) -> String {
    ModelName::of_place(&ModelPlace::replace_directory(ModelPlace::strip_extension(
      path.as_str(),
    )))
  }

  /// Names the definitions of a file by a reference as X-Ray's files write it: a path below the directory of all
  /// models, with or without the extension.
  pub(crate) fn of_reference(reference: &str) -> String {
    let reference: String = reference.trim().to_lowercase();

    ModelName::of_place(&format!(
      "{}\\{}",
      ModelName::DIRECTORY,
      ModelPlace::strip_extension(&reference)
    ))
  }

  /// Names the masks that the partitions of a bank become.
  pub(crate) fn of_parts(parts: &[SkeletonPart]) -> Vec<String> {
    Self::clean_all(&parts.iter().map(|it| it.name.as_str()).collect::<Vec<&str>>())
  }

  /// Cleans the names of one file. Two that differ, but for their case, stay different: a number follows the one that
  /// had to change.
  pub(crate) fn clean_all(names: &[&str]) -> Vec<String> {
    let sources: Vec<String> = names.iter().map(|it| it.to_lowercase()).collect();
    let mut taken: HashSet<String> = sources
      .iter()
      .filter(|it| ModelName::clean(it) == **it)
      .cloned()
      .collect();
    let mut cleaned: HashMap<&str, String> = HashMap::default();

    for source in &sources {
      let name: String = ModelName::clean(source);

      if name == *source || cleaned.contains_key(source.as_str()) {
        continue;
      }

      let name: String = std::iter::once(name.clone())
        .chain((2_usize..).map(|it| format!("{name}_{it}")))
        .find(|it| !taken.contains(it))
        .unwrap_or(name);

      taken.insert(name.clone());
      cleaned.insert(source, name);
    }

    sources
      .iter()
      .map(|it| cleaned.get(it.as_str()).unwrap_or(it).clone())
      .collect()
  }
}
