use xrf_definition::{DefinitionLayer, DefinitionNames, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader, DefinitionReference, DefinitionValue};

use crate::definition::sound_definition_kind::SoundDefinitionKind;

/// Returns the names of the sound definitions `names`, for a loader whose definitions refer to them.
pub fn sound_names(names: &[&str]) -> DefinitionNames {
  let headers: String = names.iter().map(|name| format!("[sound.{name}]\n")).collect();

  DefinitionLoader::new(
    DefinitionKinds::default(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("sounds.ltx"),
        bytes: headers.into_bytes(),
      }],
    }],
  )
  .collect_names()
}

/// Returns a reference to the sound definition `name`.
///
/// # Panics
///
/// Panics at a name that no definition can have.
pub fn sound(name: &str) -> Option<DefinitionReference<SoundDefinitionKind>> {
  Some(DefinitionReference::parse(name).expect("a name"))
}
