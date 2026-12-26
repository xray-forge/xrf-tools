/// Marks of the helpers for the present pass: whether marked models are tinted and outlined, and whether everything
/// outside the marks and the selection fades ("Fade the rest").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PresentMarks {
  pub is_marked: bool,
  pub is_rest_faded: bool,
}
