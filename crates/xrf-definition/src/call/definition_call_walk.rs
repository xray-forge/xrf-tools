use std::sync::Arc;

use crate::call::definition_call_holder::DefinitionCallHolder;
use crate::call::definition_call_place::DefinitionCallPlace;
use crate::call::definition_calls::DefinitionCalls;

/// Walk over the schema of a kind, whose parts are each a `T`, for the places where calls stand.
pub struct DefinitionCallWalk<'a, T, F, C> {
  /// Returns the fields of a part that hold parts.
  list_parts: F,
  /// Returns the calls that stand for a part, `None` for one written as a record alone.
  find_calls: C,
  /// Parts around the one being walked, the outermost first.
  open: Vec<&'a T>,
}

impl<'a, T, F, C> DefinitionCallWalk<'a, T, F, C>
where
  F: Fn(&'a T) -> Vec<(&'a str, DefinitionCallHolder, &'a T)>,
  C: Fn(&'a T) -> Option<DefinitionCalls>,
{
  /// Creates the walk from how a part lists the fields that hold parts, and how it tells its calls.
  pub const fn new(list_parts: F, find_calls: C) -> Self {
    Self {
      list_parts,
      find_calls,
      open: Vec::new(),
    }
  }

  /// Returns the places inside `part`. One that is inside itself is not walked again, so calls deeper there are
  /// written as records.
  pub fn list_places(mut self, part: &'a T) -> Vec<DefinitionCallPlace> {
    let mut places: Vec<DefinitionCallPlace> = Vec::new();

    self.walk(part, &[], &mut places);

    places
  }

  fn walk(&mut self, part: &'a T, path: &[String], places: &mut Vec<DefinitionCallPlace>) {
    if self.open.iter().any(|open| std::ptr::eq(*open, part)) {
      return;
    }

    self.open.push(part);

    for (name, holder, inner) in (self.list_parts)(part) {
      let field: Vec<String> = [path, &[String::from(name)]].concat();
      let item: Vec<String> = match holder {
        DefinitionCallHolder::Part => field.clone(),
        DefinitionCallHolder::List => [field.as_slice(), &[String::from(DefinitionCallPlace::NUMBER)]].concat(),
        DefinitionCallHolder::Map => [field.as_slice(), &[String::from(DefinitionCallPlace::NAME)]].concat(),
      };

      if let Some(calls) = (self.find_calls)(inner).map(Arc::new) {
        if holder == DefinitionCallHolder::List {
          places.push(DefinitionCallPlace {
            path: field,
            is_list: true,
            calls: Arc::clone(&calls),
          });
        }

        places.push(DefinitionCallPlace {
          path: item.clone(),
          is_list: false,
          calls,
        });
      }

      self.walk(inner, &item, places);
    }

    self.open.pop();
  }
}
