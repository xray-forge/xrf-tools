use std::ops::Range;

use xrf_xml::XmlElementSpan;

use crate::conversation::dialog_element::DialogElement;
use crate::conversation::dialog_element_kind::DialogElementKind;
use crate::conversation::dialog_parse_issue::DialogParseIssue;
use crate::conversation::dialog_parse_issue_kind::DialogParseIssueKind;
use crate::conversation::dialog_phrase::DialogPhrase;

/// Conversation with its id, the conditions gating it, and its phrases.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Dialog {
  id: String,
  priority: Option<i32>,
  elements: Vec<DialogElement>,
  phrases: Vec<DialogPhrase>,
  range: Range<usize>,
}

impl Dialog {
  /// Id of the phrase that opens a dialog, said by whoever opens it.
  pub const ENTRY_PHRASE_ID: &'static str = "0";

  /// Element name of a dialog.
  pub(crate) const ELEMENT: &'static str = "dialog";
  const ID_ATTRIBUTE: &'static str = "id";
  const PRIORITY_ATTRIBUTE: &'static str = "priority";
  /// Attributes a `dialog` may carry.
  const ATTRIBUTES: &'static [&'static str] = &[Self::ID_ATTRIBUTE, Self::PRIORITY_ATTRIBUTE];

  pub fn new(
    id: String,
    priority: Option<i32>,
    elements: Vec<DialogElement>,
    phrases: Vec<DialogPhrase>,
    range: Range<usize>,
  ) -> Self {
    Self {
      id,
      priority,
      elements,
      phrases,
      range,
    }
  }

  pub fn get_id(&self) -> &str {
    &self.id
  }

  /// Returns the selection priority, negative for a dialog meant to sort last.
  pub fn get_priority(&self) -> Option<i32> {
    self.priority
  }

  /// Returns the dialog's own child elements in document order, without the phrases.
  pub fn get_elements(&self) -> &[DialogElement] {
    &self.elements
  }

  /// Returns the phrases in document order, whether or not a `phrase_list` holds them.
  pub fn get_phrases(&self) -> &[DialogPhrase] {
    &self.phrases
  }

  /// Returns the byte range of the whole `dialog` element in the document source.
  pub fn get_range(&self) -> &Range<usize> {
    &self.range
  }

  /// Lists the values of the dialog's own elements of one kind, in document order.
  pub fn list_values_of(&self, kind: DialogElementKind) -> Vec<&str> {
    self
      .elements
      .iter()
      .filter(|element| element.get_kind() == kind)
      .map(DialogElement::get_value)
      .collect()
  }

  /// Finds the first phrase with an id; ids can repeat, and the engine also takes the first.
  pub fn find_phrase(&self, id: &str) -> Option<&DialogPhrase> {
    self.phrases.iter().find(|phrase| phrase.get_id() == id)
  }

  /// Returns the phrase the dialog opens with, whose line the topic list shows.
  pub fn get_entry_phrase(&self) -> Option<&DialogPhrase> {
    self.find_phrase(Self::ENTRY_PHRASE_ID)
  }

  /// Returns whether a phrase leads back to the entry phrase; only then does the engine read the entry phrase's own
  /// conditions.
  pub fn is_entry_phrase_revisited(&self) -> bool {
    self
      .phrases
      .iter()
      .any(|phrase| phrase.list_next().contains(&Self::ENTRY_PHRASE_ID))
  }

  /// Returns whether the dialog declares any phrase.
  ///
  /// A dialog without phrases is valid: `dm_traveler_dialog` has only a precondition and an init function, and a script
  /// builds its phrases at runtime.
  pub fn has_phrases(&self) -> bool {
    !self.phrases.is_empty()
  }

  /// Reads one `dialog` and collects what the schema does not describe, or returns `None` for a dialog without an id.
  pub(crate) fn read(element: &XmlElementSpan, issues: &mut Vec<DialogParseIssue>) -> Option<Self> {
    let Some(id) = element.find_attribute(Self::ID_ATTRIBUTE) else {
      issues.push(DialogParseIssue::new(
        DialogParseIssueKind::MissingId,
        None,
        None,
        String::from(Self::ELEMENT),
        element.get_element_range().clone(),
      ));

      return None;
    };

    DialogParseIssue::report_unknown_attributes(element, Self::ATTRIBUTES, Some(id), None, issues);

    let priority: Option<i32> = Self::read_priority(element, id, issues);
    let mut elements: Vec<DialogElement> = Vec::new();
    let mut phrases: Vec<DialogPhrase> = Vec::new();

    for child in element.get_children() {
      match child.get_name() {
        // Shipped files hold both shapes: 499 dialogs wrap their phrases, and one writes a bare `<phrase id="0"/>`.
        // Each phrase records its shape, so an insertion can match the file.
        DialogPhrase::LIST_ELEMENT => phrases.extend(
          child
            .children_named(DialogPhrase::ELEMENT)
            .filter_map(|phrase| DialogPhrase::read(phrase, id, true, issues)),
        ),
        DialogPhrase::ELEMENT => phrases.extend(DialogPhrase::read(child, id, false, issues)),
        name => {
          if !DialogElementKind::from_name(name).is_valid_for_dialog() {
            issues.push(DialogParseIssue::new(
              DialogParseIssueKind::UnknownElement,
              Some(id.to_owned()),
              None,
              name.to_owned(),
              child.get_element_range().clone(),
            ));
          }

          elements.push(DialogElement::from(child));
        }
      }
    }

    Some(Self::new(
      id.to_owned(),
      priority,
      elements,
      phrases,
      element.get_element_range().clone(),
    ))
  }

  /// Reads `priority`, reporting a value that is not an integer.
  fn read_priority(element: &XmlElementSpan, id: &str, issues: &mut Vec<DialogParseIssue>) -> Option<i32> {
    let raw: &str = element.find_attribute(Self::PRIORITY_ATTRIBUTE)?;

    match raw.trim().parse::<i32>() {
      Ok(priority) => Some(priority),
      Err(_) => {
        issues.push(DialogParseIssue::new(
          DialogParseIssueKind::InvalidPriority,
          Some(id.to_owned()),
          None,
          raw.to_owned(),
          element.get_element_range().clone(),
        ));

        None
      }
    }
  }
}
