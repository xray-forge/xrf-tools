#[cfg(windows)]
#[test]
#[expect(
  unsafe_code,
  reason = "reads the calling thread's priority back through the Win32 API"
)]
fn raises_the_calling_thread_alone_above_normal() {
  use std::thread;

  use windows::Win32::System::Threading::{
    GetCurrentThread, GetThreadPriority, THREAD_PRIORITY_ABOVE_NORMAL, THREAD_PRIORITY_NORMAL,
  };

  use crate::ThreadPriority;

  // SAFETY: the pseudo handle of the calling thread is always valid.
  let read = || unsafe { GetThreadPriority(GetCurrentThread()) };
  let raised: (bool, i32) = thread::spawn(move || (ThreadPriority::AboveNormal.set_for_current_thread(), read()))
    .join()
    .expect("the raised thread ends");

  assert_eq!(raised, (true, THREAD_PRIORITY_ABOVE_NORMAL.0));
  assert_eq!(
    thread::spawn(read).join().expect("a new thread ends"),
    THREAD_PRIORITY_NORMAL.0,
    "a thread started after it is not raised"
  );
}
