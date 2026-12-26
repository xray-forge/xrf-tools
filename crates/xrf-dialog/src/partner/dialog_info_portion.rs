use xrf_xml::XmlElementSpan;

use crate::partner::dialog_partner_text::DialogPartnerText;

/// Info portion as declared, with the dialogs it opens and the portions it disables. While the actor holds it, every
/// NPC offers its dialogs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DialogInfoPortion {
  id: String,
  logical_path: String,
  dialogs: Vec<String>,
  disables: Vec<String>,
}

impl DialogInfoPortion {
  /// Element name of an info portion.
  pub(crate) const ELEMENT: &'static str = "info_portion";
  const ID_ATTRIBUTE: &'static str = "id";
  const DIALOG_ELEMENT: &'static str = "dialog";
  const DISABLE_ELEMENT: &'static str = "disable";

  /// Reads one `info_portion` of the file at `logical_path`, or returns `None` when it has no id.
  pub(crate) fn read(element: &XmlElementSpan, logical_path: &str) -> Option<Self> {
    let id: &str = element.find_attribute(Self::ID_ATTRIBUTE)?;

    Some(Self {
      id: id.to_owned(),
      logical_path: logical_path.to_owned(),
      dialogs: DialogPartnerText::all(element, Self::DIALOG_ELEMENT),
      disables: DialogPartnerText::all(element, Self::DISABLE_ELEMENT),
    })
  }

  pub fn get_id(&self) -> &str {
    &self.id
  }

  /// Returns the logical path of the declaring file.
  pub fn get_logical_path(&self) -> &str {
    &self.logical_path
  }

  /// Returns the dialogs the info portion opens, in declaration order; most open none.
  pub fn get_dialogs(&self) -> &[String] {
    &self.dialogs
  }

  /// Returns the info portions taken away when this one is given (`<disable>`), in declaration order.
  pub fn get_disables(&self) -> &[String] {
    &self.disables
  }
}
