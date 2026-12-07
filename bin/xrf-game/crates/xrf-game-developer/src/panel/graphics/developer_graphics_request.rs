/// Graphics panel settings request, applied as the console applies it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeveloperGraphicsRequest {
  /// Sets the setting at dotted `path` to `value`, as the console line writes both.
  Setting { path: String, value: String },
  /// Turns GPU pass timing on or off.
  GpuTimed { is_timed: bool },
}
