/// Panics with its message on drop; in thread-local data that happens during teardown.
pub(crate) struct PanicOnDrop(pub &'static str);

impl Drop for PanicOnDrop {
  fn drop(&mut self) {
    panic!("{}", self.0);
  }
}
