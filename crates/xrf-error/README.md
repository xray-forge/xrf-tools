# xrf-error

The error and result types every XRF crate and binary shares:

- `XrfError`, one enum of failure kinds;
- `XrfResult<T = ()>`, an alias for `Result<T, XrfError>`.

Format crates, the CLI and the editor's commands all return them, so a failure keeps its kind from the reader that
found it to the surface that reports it.

## Return a typed error

```rust
use xrf_error::{XrfError, XrfResult};

fn require_section(name: &str) -> XrfResult<&str> {
  if name.is_empty() {
    return Err(XrfError::new_invalid_error("Section name is empty"));
  }

  Ok(name)
}

fn main() -> XrfResult {
  assert_eq!(require_section("actor")?, "actor");
  assert!(matches!(require_section(""), Err(XrfError::Invalid { .. })));

  Ok(())
}
```

Message-only variants get a `new_<variant>_error(impl Into<String>)` constructor from
[xrf-error-derive](../xrf-error-derive/README.md). Variants with structured context have handwritten constructors:

- `new_io_error(message, kind)`;
- `new_ltx_parse_error(line, col, message)` and `new_ltx_scheme_error(section, field, message)`.

Keep that context rather than formatting it into a message.

## Choose a variant

Match on the variant when behavior depends on the cause; the `Display` text is for people. The variants are few on
purpose: a caller that must tell more causes apart gets a domain error type, as `xrf_shaders::XrayShaderLoadError`
separates a missing include from a cycle.

| Variant                 | Meaning                                                                         |
| ----------------------- | ------------------------------------------------------------------------------- |
| `Invalid`               | Malformed, undecodable or out-of-range data, or an unusable request             |
| `NotFound`              | A requested file, asset, section or value is absent                             |
| `Io`                    | Host I/O failed; `kind` keeps the `std::io::ErrorKind`                          |
| `Serialization`         | A value cannot be written to its binary format                                  |
| `LtxParse`, `LtxScheme` | LTX text fails to parse at `line:col`, or a scheme declaration is malformed     |
| `NotImplemented`        | The requested operation or format variant is not supported                      |
| `Cancelled`             | The operation stopped at a safe boundary because cancellation was requested     |
| `Unexpected`            | An internal state that should not occur                                         |
| `Serde`                 | A JSON value cannot be read or written                                          |
| `Generic`               | Converted from boxed `dyn Error` failures                                       |

`Cancelled` is control flow, not a failure. It lets a cancellation check use `?` and stop a parallel iterator. An
operation catches its own `Cancelled` and reports what it completed, so a `Cancelled` reaching a caller means a missed
catch. See [xrf-job](../xrf-job/README.md) for cancellation.

## Conversions

`?` converts these standard library errors through the `From` impls beside [the variants](src/xrf_error.rs):

| Source                         | Variant             |
| ------------------------------ | ------------------- |
| `std::io::Error`               | `Io`, with its kind |
| `Box<dyn Error + Send + Sync>` | `Generic`           |

Map a `serde_json` or `image` error at the call with [`MapXrfErr`](src/map_xrf_err.rs): `map_serde_err()` gives
`Serde` and `map_invalid_err()` gives `Invalid`. They have no `From` impl because xrf-error does
not depend on those libraries, and Rust's orphan rule keeps a dependent crate from adding one. Call the trait only on
another library's error: on an `XrfResult` it compiles and replaces the variant.

```rust
use xrf_error::{MapXrfErr, XrfError};

// A JSON reader would call `serde_json::from_str(text)` here; this crate has no `serde_json` to call.
let parsed: Result<u32, &str> = Err("expected value at line 1 column 1");

assert!(matches!(parsed.map_serde_err(), Err(XrfError::Serde { .. })));
```

Any other error needs an explicit `map_err` to the variant that describes it. Wrapping everything as `Invalid` loses
distinctions callers act on, such as a missing file (`Io` with `ErrorKind::NotFound`) against an unreadable one.

## Errors versus findings

- `XrfError` does not serialize. An IPC command or CLI report carries it as its `Display` text.
- A problem in the data being judged is a finding, not an error: each domain has its own finding type
  (`xrf_ltx_project::LtxFinding`, `xrf_environment::EnvironmentFinding`). A config that breaks its scheme is a finding;
  `LtxScheme` means the scheme file itself cannot be read.
- The crate does not log errors, choose exit codes, or decide how a UI shows them.

## Checks

Run `cargo test --locked -p xrf-error` from the repository root.

Sources: the [variants, constructors and conversions](src/xrf_error.rs) and the [result alias](src/xrf_result.rs).
