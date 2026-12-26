use std::borrow::Cow;

/// Returns a section name lowercased, as `CInifile::Load` stores headers and `CInifile::r_section` looks them up; a
/// name already lowercase is borrowed.
pub fn fold_section_name(name: &str) -> Cow<'_, str> {
  if name.chars().any(char::is_uppercase) {
    Cow::Owned(name.to_lowercase())
  } else {
    Cow::Borrowed(name)
  }
}
