# xrf-minidump

Reads the minidump of a crashed program and names the calls on every thread's stack. It reads dumps of x86-64
Windows and of macOS programs, on any system.

```rust,no_run
use std::path::{Path, PathBuf};

use xrf_minidump::{CrashDump, CrashDumpReport, SymbolDirectories};

# fn main() -> xrf_error::XrfResult {
let symbols: SymbolDirectories = SymbolDirectories::new(vec![PathBuf::from("xrf-game-symbols")]);
let report: CrashDumpReport = CrashDump::read(Path::new("crash.dmp"))?.decode(&symbols)?;
# Ok(())
# }
```

## Symbols

A module's executable and symbols are looked for by name in the given directories, then where the dump says they were,
but only if that is a path of this machine. A file counts only if its id is the one in the dump, so another build's symbols
never name a call wrongly.

- Windows: the `.exe` or `.dll` tells how to walk the stack, and the `.pdb` names the calls. Both are needed for a whole
  backtrace.
- macOS: the executable does both, with the `.dSYM` beside it or the object files it was linked from.

Without a module's files its calls keep their module and offset, and the walk goes on by frame pointers. Where those end
it searches the stack's memory. It marks what a search finds as guessed, which on Windows is all of this, as code there
keeps no frame pointers. A guessed call may be left over from an earlier one, and real ones may be missing.

## Limits

- A macOS dump of a stack overflow holds no stack, so only the innermost call is known.
- Libraries of the system are not named.
- On macOS only a `.dSYM` is checked to be of the same build. Object files rebuilt since give wrong lines.
- Of a thread the innermost 5,000 calls are kept, and a stack over 16 MiB is not walked.

## Dependencies

This crate owns `minidump` and `minidump-unwind`, which read dumps, `framehop`, which unwinds, and `pdb-addr2line` and
`addr2line`, which name addresses. Only `xrf-cli` uses it: the game writes dumps through `xrf-crash` and reads none.

## Checks

Run `cargo test -p xrf-minidump` from the repository root. On Windows and macOS its tests crash a program of their own
and decode the dump.
