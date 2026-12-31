use xrf_definition::DefinitionKey;

/// Names of the definitions of models, which come from the places of their files.
pub struct ModelName;

impl ModelName {
  /// Directory of every model, which a name leaves out.
  pub const DIRECTORY: &'static str = "models";

  /// Parts of the definitions of a model. A name ends before one, so none of its segments may be one.
  const PARTS: [&'static str; 5] = ["bones", "clips", "masks", "material_remaps", "provenance"];
  /// Character added to a name that is a part or a number.
  const SUBSTITUTE: char = '_';

  /// Names the definitions of the file at `place`, a path without its extension: dots stand between directories.
  pub fn of_place(place: &str) -> String {
    let place: String = place.trim().to_lowercase().replace('/', "\\");

    place
      .strip_prefix(Self::DIRECTORY)
      .and_then(|it| it.strip_prefix('\\'))
      .unwrap_or(&place)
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

  /// Returns `name` as [`DefinitionKey::clean_name`] does, with `_` before a number, which would be a place in a list.
  pub fn clean(name: &str) -> String {
    let mut cleaned: String = DefinitionKey::clean_name(name);

    if !name.is_empty() && name.bytes().all(|it| it.is_ascii_digit()) {
      cleaned.insert(0, Self::SUBSTITUTE);
    }

    cleaned
  }
}
