use xray_spawn::AlifeClass;
use xrf_ltx::Section;

/// Config section whose objects are of one entity.
#[derive(Clone, Debug)]
pub(crate) struct EntitySection<'a> {
  /// Name in the config.
  pub(crate) name: &'a str,
  /// Name of the entity, with dots replaced by underscores.
  pub(crate) definition_name: String,
  pub(crate) section: &'a Section,
  pub(crate) class: AlifeClass,
}
