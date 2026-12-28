# xrf-crash

Writes a minidump when a program crashes: a snapshot of every thread's stack that a debugger opens with the symbols of
the same build. A crashed process cannot be trusted to write its own, so a second process, the monitor, writes it.

- `CrashClient` runs in the watched program. It catches native crashes and asks the monitor for dumps.
- `CrashMonitor` runs in the monitor process until the program's process is gone, and then returns, so a message to the
  user can follow. It calls the program's own `CrashMonitorHandler`, which decides where the dump goes and what is
  written beside it.
- `CrashCause` tells a native crash's reason, such as an access violation.
- `DeliberateCrash` crashes the calling program on purpose, to check all of this.

```rust,no_run
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use xrf_crash::{CrashCause, CrashClient, CrashMonitor, CrashMonitorHandler};
use xrf_error::XrfResult;

struct Reports;

impl CrashMonitorHandler for Reports {
  fn take_message(&self, _message: Vec<u8>) {}

  // Called before the crash's dump, so that the report is safe even if the dump never ends.
  fn report_crash(&self, _cause: CrashCause) {}

  fn place_dump(&self, _is_crash: bool) -> XrfResult<PathBuf> {
    Ok(PathBuf::from("crashes/crash.dmp"))
  }

  fn take_dump(&self, _dump: XrfResult<PathBuf>) {}
}

const FLAG: &str = "--crash-monitor";

// The same executable is both processes, so it asks first which one it is.
if let Some(socket) = CrashMonitor::find_socket(FLAG) {
  return CrashMonitor::run(&socket, Arc::new(Reports));
}

let mut monitor: Command = Command::new(std::env::current_exe()?);

monitor.arg(FLAG);

let client: CrashClient = CrashClient::start("program", monitor)?;

client.send_message(b"what the monitor should know of the run")?;

// A panic hook tells the panic first, so the monitor knows of it even if the program ends before the dump.
client.send_message(b"the panic")?;
client.request_dump()?;

// The dump of a freeze is as of the thread that is stuck, by the system's id of it.
# let stuck: u32 = 0;
client.request_dump_of(stuck)?;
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
| Freeze                                 | On `request_dump` | On `request_dump`  |

Windows ends a process at once on a fast fail, which no handler in it sees. A release build's panic ends in one, so a
panic hook asks for its dump first.

A program holds one `CrashClient`. It may ask for `CrashClient::ASKED_DUMPS` dumps and go on, and a crash still gets its
own after them. Dumps hold stacks, registers and the list of loaded modules, not the heap.

After the dump of a panic, an abort that ends the process is one more crash on macOS, so a handler that reports a run
once refuses it.

The monitor learns that the program is gone, but not why. A program tells its monitor when it ends well, so that a
silent end can be told apart.

## Limits

- Windows and macOS only. The crate is empty on Linux.
- A monitor stuck in one call for ten seconds, such as in a dump, ends itself, so the program is let go.
- On Windows a second thread that crashes during the first one's dump may end the process before the dump is whole.
- On macOS a crashed program ends with code 139 instead of its signal, so the system writes no crash report of its own.
  Under a debugger `CrashClient::start` refuses, as each breakpoint would be a crash.
- The monitor's socket is in the temporary directory, whose path may be at most about 70 bytes long.

## Checks

Run `cargo test --locked -p xrf-crash` from the repository root. The tests crash child processes of their own.
