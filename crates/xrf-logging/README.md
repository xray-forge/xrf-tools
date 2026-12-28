# xrf-logging

Logging for native applications: every record goes to the console and to the run's log file, panics included, so
release builds without a console still leave a log. The editor, the game and the game's MCP bridge use it, each under
its own name; the console is standard error, never standard output.

## Setup

`LogSetup { application, version, directories, levels, tail, watches }.install()` installs the process logger once,
before anything logs. It returns the run (`LogRun`), or `None` when no directory accepted the log.

- `levels` (`LogLevels`, built from a `LogFilter`) decides which records pass. `set` changes the level for all targets
  or a target prefix at runtime, and `None` removes the change. Threads cache the filter, so a record costs one atomic
  read. The game's console changes levels (`log level`); the editor does not.
- `LogFilter::from_environment()` reads `RUST_LOG`. Without it the level is debug in debug builds and info in release,
  with naga, wgpu, offset_allocator, NGX's `xrf_dlss::ngx` and Symphonia's crates held at warn because their debug
  output stalls the render thread or floods the log a line per sound. `with_defaults(directives)` replaces that default
  with a host's own rules; the game's MCP bridge uses it to log warnings only. Hosts that read their own records outside
  the logger, such as the editor's UI log, filter with the same `LogFilter`.
- `tail`, a `LogTail`, keeps passing records at or above its level as `LogEntry` values (level, target, message) for an
  in-app viewer such as the game's console. `take` returns a `LogTaken` with the entries and how many were dropped once
  the bounded buffer filled. `set_level` changes its level at runtime. The editor installs no tail.
- `watches`, a `LogWatches`, sees every passing record. `arm(text, left_out, waker)` returns a `LogWatch` that keeps
  the first later record whose message or target contains `text`, skips target `left_out`, and wakes `waker`. Dropping
  the watch disarms it. With no watch armed a record costs one atomic read. The game's control endpoint waits for log
  lines this way.

## Panics

Panics are logged before the default hook as a `LogPanic`: thread, location, message and a `LogBacktrace`. The
backtrace is captured regardless of `RUST_BACKTRACE`, with std's panic-handling and thread-start frames cut and
counted, and each run of two or more std frames between the program's own (`catch_unwind`, `call_once`) counted in one
line. Resolving symbols costs tens to hundreds of milliseconds, paid only on a panic. Builds without symbols keep
every frame with its address and tell where the program was loaded, so the symbols of the same build name them later.

## Reading logs

`LogRecords` reads a log file back as whole records from any offset, in bounded memory. An unended last line is shown
with ` [line not ended yet]`, and `get_end` stays before its record so the next read returns it again with any new
text.

## Run files

- A run's log is `<application>.<UTC start>.<process>.log`, such as `xrf-editor.2026-11-22T10-30-05Z.4242.log`, created
  in the first writable directory of `directories`.
- `LogRun::create_companion(suffix)` creates a companion file beside the log, such as the editor's
  `xrf-editor.<start>.<process>.ui.log`.
- A directory keeps the last `LogRun::KEPT_RUNS` runs of each application, pruning a log with its companions. Only
  exact run names are pruned, and files held by a running instance stay, their run's log with them, for a later run to
  prune. On Windows logs open without delete sharing.
- Records are written unbuffered, so a log read after a freeze or crash holds everything before it.

## Lines and time

`LogLayout` formats every log's lines, the process's and its companions', so they line up and read back alike. It is
env_logger's default format with millisecond stamps (`LogTimestamp`). `ProcessStart::stamp()`, called first in `main`,
records the process start for `get_started_at` and `get_uptime`.

## Checks

Run `cargo test --locked -p xrf-logging` from the repository root.
