use xrf_ltx::Section;
use xrf_spawn::AlifeClass;

use crate::creature::creature_sections::CreatureSections;
use crate::creature::shared_definition::SharedDefinition;
use crate::creature::shared_definitions::SharedDefinitions;

/// Reads a part of the creature section of a name and a class; `None` for one without it.
pub(crate) type CreaturePartReader =
  fn(&mut CreatureSections<'_>, &str, &Section, &AlifeClass) -> Option<SharedDefinition>;

/// A part creatures are made of, each naming one of the definitions alike creatures share.
#[derive(Debug)]
pub(crate) struct CreaturePart {
  /// The field of a creature naming it.
  pub(crate) field: &'static str,
  pub(crate) kind: &'static str,
  /// The file its definitions are written to.
  pub(crate) path: &'static str,
  pub(crate) read: CreaturePartReader,
  pub(crate) definitions: SharedDefinitions,
}
