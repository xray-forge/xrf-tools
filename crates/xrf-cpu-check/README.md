# xrf-cpu-check

Tells a user whose processor is too old for the build, where the program would otherwise stop at an illegal instruction
without a word. x86-64 builds need AVX2 and FMA (`.cargo/config.toml`); a build for an older processor, or for another
architecture, checks nothing.

`main` checks before anything else and leaves the rest to a function of its own, so no code built for AVX2 runs first:

```rust
use std::process::ExitCode;

use xrf_cpu_check::CpuCheck;

fn main() -> ExitCode {
  CpuCheck::report_to_console("xrf-cli").unwrap_or_else(run)
}

#[inline(never)]
fn run() -> ExitCode {
  ExitCode::SUCCESS
}
```

`report_to_dialog` also shows an error box on Windows, for a program started without a console.

It is a courtesy, not a guarantee: a linked library that uses AVX2 before `main` still stops the program in silence.
