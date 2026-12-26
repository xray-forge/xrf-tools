use xrf_ltx::Section;
use xrf_spawn::{AlifeClass, ClsId};

/// Config section that defines objects.
#[derive(Clone, Debug)]
pub(crate) struct ObjectSection<'a> {
  pub(crate) name: &'a str,
  /// Name of its definitions, with dots replaced by underscores.
  pub(crate) definition_name: String,
  pub(crate) section: &'a Section,
  pub(crate) class: ClsId,
  pub(crate) alife_class: AlifeClass,
}
