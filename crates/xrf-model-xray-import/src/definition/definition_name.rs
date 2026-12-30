use xray_skeleton::SkeletonPart;
use xrf_collections::{HashMap, HashSet};
use xrf_vfs::XrayLogicalPath;

use crate::model_place::ModelPlace;

/// Names in definitions, which allow only lowercase letters, digits, `_` and `-`.
pub(crate) struct DefinitionName;

impl DefinitionName {
  /// Directory of every model, which a name leaves out.
  const MODELS: &'static str = "meshes\\";
  /// Parts of the definitions of a model. A name ends before one, so none of its segments may be one.
  const PARTS: [&'static str; 4] = ["bones", "clips", "masks", "provenance"];
  /// What stands for a character that a name does not allow.
  const SUBSTITUTE: char = '_';

  /// Names the definitions of the file at `path`: its place without the extension, with dots between directories.
  pub(crate) fn of_file(path: &XrayLogicalPath) -> String {
    Self::of_path(path.as_str())
  }

  /// Names the definitions of a file by a path as X-Ray's files write it, with or without the extension.
  pub(crate) fn of_path(path: &str) -> String {
    let path: String = path.trim().to_lowercase().replace('/', "\\");
    let path: &str = path.strip_prefix(Self::MODELS).unwrap_or(&path);

    ModelPlace::strip_extension(path)
      .split('\\')
      .map(|it| {
        let mut name: String = Self::clean(it);

        if name.is_empty() || Self::PARTS.contains(&name.as_str()) {
          name.push(Self::SUBSTITUTE);
        }

        name
      })
      .collect::<Vec<String>>()
      .join(".")
  }

  /// Names the masks that the partitions of a bank become.
  pub(crate) fn of_parts(parts: &[SkeletonPart]) -> Vec<String> {
    Self::clean_all(&parts.iter().map(|it| it.name.as_str()).collect::<Vec<&str>>())
  }

  /// Returns `name` in lower case, with [`Self::SUBSTITUTE`] for each character that is not allowed, and before a
  /// number, which would be a place in a list.
  pub(crate) fn clean(name: &str) -> String {
    let is_number: bool = !name.is_empty() && name.bytes().all(|it| it.is_ascii_digit());
    let cleaned = name.chars().map(|it| match it.to_ascii_lowercase() {
      it if it.is_ascii_alphanumeric() || matches!(it, '_' | '-') => it,
      _ => Self::SUBSTITUTE,
    });

    is_number
      .then_some(Self::SUBSTITUTE)
      .into_iter()
      .chain(cleaned)
      .collect()
  }

  /// Cleans the names of one file. Two that differ, but for their case, stay different: a number follows the one that
  /// had to change.
  pub(crate) fn clean_all(names: &[&str]) -> Vec<String> {
    let sources: Vec<String> = names.iter().map(|it| it.to_lowercase()).collect();
    let mut taken: HashSet<String> = sources.iter().filter(|it| Self::clean(it) == **it).cloned().collect();
    let mut cleaned: HashMap<&str, String> = HashMap::default();

    for source in &sources {
      let name: String = Self::clean(source);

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
