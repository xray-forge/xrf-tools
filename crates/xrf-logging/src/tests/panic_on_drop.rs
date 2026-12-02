/// Value that panics with its message on drop; in thread-local data it panics during teardown.
pub(crate) struct PanicOnDrop(pub &'static str);

impl Drop for PanicOnDrop {
  fn drop(&mut self) {
    panic!("{}", self.0);
  }
}
