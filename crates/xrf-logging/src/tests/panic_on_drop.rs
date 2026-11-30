/// A value that panics as it is dropped, with its message: held in a thread's local data, it panics during the thread's
/// teardown.
pub(crate) struct PanicOnDrop(pub &'static str);

impl Drop for PanicOnDrop {
  fn drop(&mut self) {
    panic!("{}", self.0);
  }
}
