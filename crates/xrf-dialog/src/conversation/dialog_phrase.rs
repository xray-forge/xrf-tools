use std::ops::Range;

use xrf_xml::XmlElementSpan;

use crate::conversation::dialog_element::DialogElement;
use crate::conversation::dialog_element_kind::DialogElementKind;
use crate::conversation::dialog_parse_issue::DialogParseIssue;
use crate::conversation::dialog_parse_issue_kind::DialogParseIssueKind;

/// Line of a conversation, with its links and conditions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DialogPhrase {
  id: String,
  elements: Vec<DialogElement>,
  range: Range<usize>,
  is_in_phrase_list: bool,
}

impl DialogPhrase {
  /// Element name of a phrase.
  pub(crate) const ELEMENT: &'static str = "phrase";
  /// Element name of the optional wrapper of a dialog's phrases.
  pub(crate) const LIST_ELEMENT: &'static str = "phrase_list";
  const ID_ATTRIBUTE: &'static str = "id";
  /// Attributes a `phrase` may carry.
  const ATTRIBUTES: &'static [&'static str] = &[Self::ID_ATTRIBUTE];

  pub fn new(id: String, elements: Vec<DialogElement>, range: Range<usize>, is_in_phrase_list: bool) -> Self {
    Self {
      id,
      elements,
      range,
      is_in_phrase_list,
    }
  }

  /// Returns the phrase id, unique within its dialog and referenced by `next`.
  ///
  /// Ids are free labels, except that a dialog's entry phrase is `0`.
  pub fn get_id(&self) -> &str {
    &self.id
  }

  /// Returns the child elements in document order.
  pub fn get_elements(&self) -> &[DialogElement] {
    &self.elements
  }

  /// Returns the byte range of the whole `phrase` element in the document source.
  pub fn get_range(&self) -> &Range<usize> {
    &self.range
  }

  /// Returns whether a `phrase_list` holds the phrase, and not its dialog directly; an insertion must use the same
  /// form.
  pub fn is_in_phrase_list(&self) -> bool {
    self.is_in_phrase_list
  }

  /// Lists the values of every element of one kind, in document order.
  pub fn list_values_of(&self, kind: DialogElementKind) -> Vec<&str> {
    self
      .elements
      .iter()
      .filter(|element| element.get_kind() == kind)
      .map(DialogElement::get_value)
      .collect()
  }

  /// Lists the ids of the phrases that may follow this one, in document order, which is the order the player sees them
  /// in.
  pub fn list_next(&self) -> Vec<&str> {
    self.list_values_of(DialogElementKind::Next)
  }

  /// Returns the translation key of the line, the first when the phrase holds several `text` elements.
  ///
  /// An empty `<text></text>` gives `None`, since no string table can hold an empty key. Mods write thousands of them,
  /// for phrases with only actions or a silent option. [`Self::get_elements`] still returns the element.
  pub fn get_text(&self) -> Option<&str> {
    self
      .elements
      .iter()
      .find(|element| element.get_kind() == DialogElementKind::Text)
      .map(DialogElement::get_value)
      .filter(|value| !value.is_empty())
  }

  /// Returns whether selecting this phrase ends the conversation.
  pub fn is_final(&self) -> bool {
    self
      .elements
      .iter()
      .any(|element| element.get_kind() == DialogElementKind::IsFinal && element.is_enabled())
  }

  pub fn has_element_of(&self, kind: DialogElementKind) -> bool {
    self.elements.iter().any(|element| element.get_kind() == kind)
  }

  /// Reads one `phrase` of a dialog and collects what the schema does not describe, or returns `None` for a phrase
  /// without an id, which no `next` can reach.
  pub(crate) fn read(
    element: &XmlElementSpan,
    dialog_id: &str,
    is_in_phrase_list: bool,
    issues: &mut Vec<DialogParseIssue>,
  ) -> Option<Self> {
    let Some(id) = element.find_attribute(Self::ID_ATTRIBUTE) else {
      issues.push(DialogParseIssue::new(
        DialogParseIssueKind::MissingId,
        Some(dialog_id.to_owned()),
        None,
        String::from(Self::ELEMENT),
        element.get_element_range().clone(),
      ));

      return None;
    };

    DialogParseIssue::report_unknown_attributes(element, Self::ATTRIBUTES, Some(dialog_id), Some(id), issues);

    let mut elements: Vec<DialogElement> = Vec::new();

    for child in element.get_children() {
      if !DialogElementKind::from_name(child.get_name()).is_valid_for_phrase() {
        issues.push(DialogParseIssue::new(
          DialogParseIssueKind::UnknownElement,
          Some(dialog_id.to_owned()),
          Some(id.to_owned()),
          child.get_name().to_owned(),
          child.get_element_range().clone(),
        ));
      }

      elements.push(DialogElement::from(child));
    }

    Some(Self::new(
      id.to_owned(),
      elements,
      element.get_element_range().clone(),
      is_in_phrase_list,
    ))
  }
}
