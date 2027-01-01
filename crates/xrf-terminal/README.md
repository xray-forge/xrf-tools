# xrf-terminal

Standard output and standard error of an XRF program: coloured messages, and streams whose reader may leave early. Only
a program's own crates depend on it. A library sends its messages through [xrf-output](../xrf-output/README.md) and
never learns where they go.

## Write a program's own text

`StandardStream` is a locked standard stream that implements `Write`. Once its reader is gone, as after `| head -1`, it
drops what is written, so the program finishes and returns its own exit code. Any other failure, such as a full disk, is
still an error.

- End the text with a newline or a flush. Standard output keeps an unfinished line until then, and a failure to write it
  as the program exits is lost.
- It never tells that the reader left, so a loop over input that may not end needs the plain stream.

```rust
use std::io::Write;

use xrf_terminal::StandardStream;

writeln!(StandardStream::stdout(), "Wrote 3 files")?;
# Ok::<(), std::io::Error>(())
```

It holds the stream's lock until it is dropped, and never adds or removes colour.

## Show messages

`TerminalOutput` is the sink that prints the messages of `OutputOptions`:

```rust
use std::sync::Arc;

use xrf_output::{OutputOptions, OutputVerbosity};
use xrf_terminal::TerminalOutput;

let output: OutputOptions = OutputOptions::new(Arc::new(TerminalOutput::new(true)), OutputVerbosity::Normal);

xrf_output::success!(output, "Checked {} files", 3);
```

| Kind             | Stream | Colour |
| ---------------- | ------ | ------ |
| Heading, success | stdout | Green  |
| Info, verbose    | stdout | None   |
| Warning          | stderr | Yellow |
| Failure          | stderr | Red    |
| Error            | stderr | None   |

- `TerminalOutput::new(false)` leaves stdout to a document, such as a JSON report, and writes everything to stderr.
- Each stream is coloured when it is a terminal itself, or always with `CLICOLOR_FORCE`. `NO_COLOR`, `CLICOLOR` and
  `TERM` are honoured as `anstream` reads them.
- A message into a closed pipe is dropped. One that cannot be written for another reason panics, as `println!` does,
  since a sink returns no error.

## Checks

Run `cargo test --locked -p xrf-terminal` from the repository root.
