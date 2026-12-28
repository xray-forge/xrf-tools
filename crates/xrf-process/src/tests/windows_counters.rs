use windows::Win32::System::ProcessStatus::PROCESS_MEMORY_COUNTERS_EX2;

use crate::platform::PlatformProcess;
use crate::process_memory::ProcessMemory;

#[test]
fn reports_no_private_working_set_where_the_system_left_it_unfilled() {
  let memory: ProcessMemory = PlatformProcess::convert_counters(&PROCESS_MEMORY_COUNTERS_EX2 {
    PrivateUsage: 3,
    WorkingSetSize: 2,
    ..PROCESS_MEMORY_COUNTERS_EX2::default()
  });

  assert_eq!(
    memory,
    ProcessMemory {
      committed: 3,
      working_set: 2,
      private_working_set: None,
    }
  );
}
