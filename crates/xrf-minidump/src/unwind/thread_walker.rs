use std::pin::pin;
use std::task::{Context, Poll, Waker};

use framehop::{Cache, Unwinder};
use minidump::{
  Minidump, MinidumpBreakpadInfo, MinidumpException, MinidumpMiscInfo, MinidumpModuleList, MinidumpSystemInfo,
  MinidumpThread, MinidumpThreadList, MinidumpThreadNames, UnifiedMemory, UnifiedMemoryList,
};
use minidump_unwind::{CallStack, CallStackInfo, SystemInfo, walk_stack};
use xrf_error::{XrfError, XrfResult};

use crate::module::DumpModule;
use crate::symbols::SymbolDirectories;
use crate::unwind::stack_unwinder::StackUnwinder;
use crate::unwind::unwind_registers::UnwindRegisters;

/// Threads of a dump with what their stacks are walked by.
pub(crate) struct ThreadWalker<'a> {
  /// Id of the thread that crashed or asked for the dump.
  pub(crate) crashed: Option<u32>,
  threads: MinidumpThreadList<'a>,
  names: MinidumpThreadNames,
  pub(crate) memory: UnifiedMemoryList<'a>,
  misc: Option<MinidumpMiscInfo>,
  system: &'a MinidumpSystemInfo,
  modules: &'a MinidumpModuleList,
  exception: Option<&'a MinidumpException<'a>>,
}

impl<'a> ThreadWalker<'a> {
  /// Reads the threads of `dump`.
  ///
  /// # Errors
  ///
  /// Returns an error when the dump holds none.
  pub(crate) fn new(
    dump: &'a Minidump<'static, Vec<u8>>,
    system: &'a MinidumpSystemInfo,
    modules: &'a MinidumpModuleList,
    exception: Option<&'a MinidumpException<'a>>,
  ) -> XrfResult<Self> {
    Ok(Self {
      crashed: exception.map_or_else(
        || Self::find_asking_thread(dump),
        |exception| Some(exception.get_crashing_thread_id()),
      ),
      threads: dump
        .get_stream()
        .map_err(|error| XrfError::invalid(format!("the dump holds no threads: {error}")))?,
      names: dump.get_stream().unwrap_or_default(),
      memory: dump.get_memory().unwrap_or_default(),
      misc: dump.get_stream().ok(),
      system,
      modules,
      exception,
    })
  }

  /// Returns the thread that asked for a dump without an exception, which only macOS writes.
  fn find_asking_thread(dump: &Minidump<'static, Vec<u8>>) -> Option<u32> {
    let info: MinidumpBreakpadInfo = dump.get_stream().ok()?;

    info.requesting_thread_id
  }

  /// Walks every thread's stack by the unwind information of the `modules`' files in `directories`.
  ///
  /// # Errors
  ///
  /// Returns an error when the walk waits for something, which none does.
  pub(crate) fn walk<A: UnwindRegisters>(
    &self,
    modules: &[DumpModule],
    directories: &SymbolDirectories,
  ) -> XrfResult<Vec<CallStack>>
  where
    Unwinder<A, Vec<u8>>: Send,
    Cache<A>: Send,
  {
    let unwinder: StackUnwinder<'_, A> = StackUnwinder::new(modules, directories);
    let system: SystemInfo = SystemInfo {
      os: self.system.os,
      os_version: None,
      os_build: None,
      cpu: self.system.cpu,
      cpu_info: None,
      cpu_microcode_version: None,
      cpu_count: usize::from(self.system.raw.number_of_processors),
    };

    self
      .threads
      .threads
      .iter()
      .enumerate()
      .map(|(index, thread)| {
        let mut stack: CallStack = self.start(thread);
        let memory: Option<UnifiedMemory<'_, '_>> = self.find_memory(thread, &stack);

        Self::finish(walk_stack(
          index,
          (),
          &mut stack,
          memory,
          self.modules,
          &system,
          &unwinder,
        ))?;

        Ok(stack)
      })
      .collect()
  }

  /// Returns the stack of `thread` with its innermost frame alone.
  fn start(&self, thread: &MinidumpThread<'_>) -> CallStack {
    let id: u32 = thread.raw.thread_id;
    // The crashed thread's own registers are already those of its crash's handler.
    let crashed = self
      .exception
      .filter(|_| self.crashed == Some(id))
      .and_then(|exception| exception.context(self.system, self.misc.as_ref()));
    let mut stack: CallStack = crashed
      .or_else(|| thread.context(self.system, self.misc.as_ref()))
      .map_or_else(
        || CallStack::with_info(id, CallStackInfo::MissingContext),
        |context| CallStack::with_context(context.into_owned()),
      );

    stack.thread_id = id;
    stack.thread_name = self.names.get_name(id).map(|name| name.into_owned());

    stack
  }

  /// Finds the memory that the stack's pointer is in: a handler may run on a stack apart from the thread's.
  fn find_memory<'b>(&'b self, thread: &'b MinidumpThread<'a>, stack: &CallStack) -> Option<UnifiedMemory<'b, 'a>> {
    let pointer: u64 = stack.frames.first()?.context.get_stack_pointer();

    self
      .memory
      .memory_at_address(pointer)
      .or_else(|| thread.stack_memory(&self.memory))
  }

  /// Runs a walk to its end at once: it waits only for a provider of symbols, and [`StackUnwinder`] never waits.
  fn finish(walk: impl Future<Output = ()>) -> XrfResult<()> {
    match pin!(walk).poll(&mut Context::from_waker(Waker::noop())) {
      Poll::Ready(()) => Ok(()),
      Poll::Pending => Err(XrfError::internal("the stack walk waits for something")),
    }
  }
}
