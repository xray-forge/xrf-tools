# xrf-logging

How a native application logs: every record to the console and to the run's own log file, panics included, so a
release build, which has no console, still leaves one behind. The desktop app and the game both log through it, each
under its own name.

## Starting

`LogSetup { application, version, directories, levels, tail, watches }.install()` installs the process's logger once,
before anything logs, and answers the run (`LogRun`), none where no directory took its log. `levels` (`LogLevels`, made
from a `LogFilter`) decide which records pass: the start's rules until a level is set (`set`, for every target or the
targets a name starts, `None` taking it back), then a filter rebuilt with the changes laid over the start's, which each
logging thread keeps with its generation, so a record costs one atomic read and takes no lock. The game's console sets
them (`log_level`); the app holds them unchanged.

A panic is logged before the default hook as `LogPanic`: its thread, place and message and a backtrace
(`LogBacktrace`, captured whatever `RUST_BACKTRACE` says, std's frames handling the panic and starting the thread cut
and counted), its frames the record's further lines. Capturing resolves symbols, tens to hundreds of milliseconds, on a
panic alone. Where no frame is named as the program's own, as in a release build stripped of its symbols (std's frames
named, the program's `<unknown>` or the nearest system export), nothing is cut: the record says so and keeps every frame
with its address.

`LogRecords` reads a log file back as its records, each its first line and every further line, from any place in it,
in bounded memory. A last line the file ends within is shown, marked ` [line not ended yet]`, and its record left for
the next read (`get_end` stays before it), so a game that died mid-write still shows what it wrote.

A `LogTail` given as `tail` also keeps the records it passes, at its level or above, as entries (`LogEntry`: level,
target, message) an application's own viewer takes (`take`, a `LogTaken`), as the game's console does; it holds a
bounded number not yet taken, the oldest let go first and counted in the take's `dropped`. Its level may change as the
application runs (`set_level`), so a viewer asks for debug records only while it shows them; the logger's own filter
still decides what reaches it. The desktop app installs none. `LogWatches` given as `watches` are shown every record
the levels pass: a `LogWatch` armed on them (`arm(text, left_out, waker)`) keeps the first record logged from then
whose message or target holds its text, as written, leaving out every record of the target `left_out` names exactly,
and wakes its waker, outside the lock; dropped, it is disarmed. While none is armed a record costs one atomic read. The
game's control endpoint waits for a log line through one; the app arms none.

`LogFilter::from_environment()` reads `RUST_LOG`, else the build's default level (debug in a debug build, info in a
release one) with naga and wgpu held to warnings, whose debug lines run to millions a shader compile and stall the
render thread; a host reading its own records apart from the logger, as the app's UI log does, filters them by the
same `LogFilter`.

## Runs and their files

- A run's log is `<application>.<UTC start>.<process>.log`, such as `xrf-app.2026-11-22T10-30-05Z.4242.log`, made in
  the first of `directories` that takes it. The start, to the second, sorts as time does; the process tells two runs of
  one second apart.
- `LogRun::create_companion(suffix)` makes a file of the run beside its log, such as the app's
  `xrf-app.<start>.<process>.ui.log`.
- A directory keeps the last `LogRun::KEPT_RUNS` runs of the application, each log and its companions pruned together.
  Only the exact names a run writes are pruned: another application's runs and the single logs earlier versions wrote
  stay. A file a running instance holds stays too; on Windows a log is opened without delete sharing.
- Each record is written as it comes, unbuffered, so a log read after a freeze or a crash holds everything before it.

## Lines and the clock

`LogLayout` lays every line out as env_logger's default format does, stamped to the millisecond (`LogTimestamp`), so
a log and its companions read side by side. `ProcessStart::stamp()`, called first in `main`, fixes when the process
began, for the dates (`get_started_at`) and the uptime (`get_uptime`) a host reports.

## Checks

Run `cargo test --locked -p xrf-logging` from the repository root.
