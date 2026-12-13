/// Graphics panel settings request, applied as the console applies it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DevtoolsGraphicsRequest {
  /// Sets the setting at dotted `path` to `value`, as the console line writes both, or unsets it for `None`.
  Setting { path: String, value: Option<String> },
  /// Turns GPU pass timing on or off.
  GpuTimed { is_timed: bool },
}
