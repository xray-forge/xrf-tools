# xrf-process

Reads running processes, ends the current one, keeps it at full speed and makes native libraries callable in it, through
one interface for Windows, macOS and Linux.

```rust
use xrf_process::Process;

let process: Process = Process::current();

if let Ok(memory) = process.read_memory() {
  println!("{} bytes committed", memory.committed);
}

assert!(process.find_executable().is_ok_and(|executable| executable.is_some()));
```

- `Process` names a process by its id. A system reuses the id of an exited process, so compare `find_executable` with
  the expected program before trusting an id read from a file.
- `Process::get_current_load_address` tells where the executable was loaded, to read recorded code addresses with the
  build's symbols later.
- `Process::is_current_traced` tells whether a debugger follows the process, on macOS only: there a crash handler takes
  the debugger's place.
- `Process::terminate_current` runs no destructor and no exit handler. Use it only when threads are stuck, and flush the
  log first.
- `ProcessActivity::hold` keeps the process at full speed until it is dropped, for unwatched work whose results are
  awaited, such as a game driven in a hidden window.
- `ProcessLibrary::load_linked` makes a library the binary links against callable. Windows binaries delay-load theirs,
  so it is loaded there by path; elsewhere the system loaded it at start, and the call only checks that.
- `ProcessLibrary::load_system` loads a library of the operating system, on Windows only.

## Systems

| Call                | Windows                                            | macOS                         | Linux             |
| ------------------- | -------------------------------------------------- | ----------------------------- | ----------------- |
| `read_memory`       | Every figure; the private set from Windows 10 1809 | Footprint and resident memory | Unsupported       |
| `find_executable`   | Yes                                                | Yes                           | Yes               |
| `withhold_streams`  | Yes                                                | Nothing to do                 | Nothing to do     |
| `terminate_current` | Yes                                                | Yes                           | Yes               |
| `hold`              | Nothing to do                                      | Keeps App Nap off             | Nothing to do     |
| `load_linked`       | Loads the file                                     | Checks the symbol             | Checks the symbol |
| `load_system`       | Loads from System32 alone                          | Unsupported                   | Unsupported       |

An unsupported call returns an error of `ErrorKind::Unsupported`. For a process that does not run, `read_memory` returns
`ErrorKind::NotFound` and `find_executable` returns `None`.

Every system call is in the private `platform` module. `load_linked` is `unsafe`: loading a library runs its code, and
only the caller knows where the file came from.

`ProcessMemory` serializes in camelCase. The `typescript-bindings` feature adds its Specta type for the frontend.

## Checks

Run `cargo test --locked -p xrf-process` from the repository root. The tests read the test process itself and a child
that has exited.
