# xrf-crash

Writes a minidump when a program crashes: a snapshot of every thread's stack that a debugger opens with the symbols of
the same build. A crashed process cannot be trusted to write its own, so a second process, the monitor, writes it.

- `CrashClient` runs in the watched program. It catches native crashes and asks the monitor for dumps.
- `CrashMonitor` runs in the monitor process until the program ends. It calls the program's own `CrashMonitorHandler`,
  which decides where dumps go and what is written beside them.
- `CrashCause` tells a native crash's reason, such as an access violation.
- `DeliberateCrash` crashes the calling program on purpose, to check all of this.

```rust,no_run
use std::path::{Path, PathBuf};
use std::process::Command;

use xrf_crash::{CrashCause, CrashClient, CrashMonitor, CrashMonitorHandler};
use xrf_error::XrfResult;

struct Reports;

impl CrashMonitorHandler for Reports {
  fn take_context(&self, _context: Vec<u8>) {}

  fn place_dump(&self) -> XrfResult<PathBuf> {
    Ok(PathBuf::from("crashes/native.dmp"))
  }

  fn report_crash(&self, _cause: Option<CrashCause>, _dump: XrfResult<PathBuf>) {}
}

const FLAG: &str = "--crash-monitor";

// The same executable is both processes, so it asks first which one it is.
if let Some(socket) = CrashMonitor::find_socket(FLAG) {
  return CrashMonitor::run(&socket, Reports);
}

let mut monitor: Command = Command::new(std::env::current_exe()?);

monitor.arg(FLAG);

let client: CrashClient = CrashClient::start("program", monitor)?;

client.send_context(b"what the monitor should know of the run")?;
client.request_dump(Path::new("crashes/panic.dmp"))?;
# Ok::<(), xrf_error::XrfError>(())
```

## What is caught

| Crash                                  | Windows           | macOS              |
| -------------------------------------- | ----------------- | ------------------ |
| Bad memory access, illegal instruction | Yes               | Yes                |
| Stack overflow                         | Yes               | Yes, as bad access |
| `abort` of the C runtime               | Yes               | Yes                |
| `std::process::abort` and fast fails   | No, see below     | Yes                |
| Rust panic                             | On `request_dump` | On `request_dump`  |

Windows ends a process at once on a fast fail, which no handler in it sees. A release build's panic ends in one, so a
panic hook asks for its dump first.

A program holds one `CrashClient` and gets one dump: the first crash is kept. Dumps hold stacks, registers and the list
of loaded modules, not the heap.

## Limits

- Windows and macOS only. The crate is empty on Linux.
- The monitor's socket is in the temporary directory, whose path may be at most about 70 bytes long.

## Checks

Run `cargo test --locked -p xrf-crash` from the repository root. The tests crash child processes of their own.
