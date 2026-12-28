# xrf-cpu-check

Tells the user that the processor is too old for the build, instead of letting the program die on an illegal
instruction.

x86-64 builds target `x86-64-v3` and need AVX2 and FMA (see `.cargo/config.toml`). The check asks the processor for AVX2
and FMA, and the operating system whether it keeps the wide registers, which it can leave off. A build without AVX2, or
for another architecture, checks nothing and always passes.

Call it first in `main`, and keep the rest of the program in a separate function marked `#[inline(never)]`, so no
AVX2 code runs before the check:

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

| Function            | On an unsupported processor                                                      |
| ------------------- | -------------------------------------------------------------------------------- |
| `report_to_console` | Prints the reason to standard error and returns `Some(ExitCode::FAILURE)`        |
| `report_to_dialog`  | Does the same and, on Windows, shows an error box for programs without a console |

Both return `None` when the processor is supported.

The check runs on the very processor it refuses, but is compiled for the newer one like everything else. Keep it to the
standard library and plain system calls with fixed text: a string conversion in a helper crate can compile to AVX and
stop the program before the box shows.

The check cannot help when a linked library runs AVX code before `main`; the program still stops without a message. The
game on Windows is such a program: Jolt fills its shape tables in static initialisers, which are built for AVX2.

Run `cargo test --locked -p xrf-cpu-check` from the repository root.
