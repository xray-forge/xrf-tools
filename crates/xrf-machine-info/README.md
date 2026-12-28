# xrf-machine-info

Reads the facts of the machine an XRF application runs on, for its About view, startup log and crash reports: operating
system, kernel, processor architecture and counts, and physical memory.

```rust
use xrf_machine_info::MachineInfo;

let machine: MachineInfo = MachineInfo::read();

println!("{}; {}; {}", machine.format_system(), machine.format_processors(), machine.format_memory());
```

- The facts stay the same while the application runs, so read them once.
- A fact the system does not tell is `None`, or zero for a count or a size; the `format_*` texts then say `unknown` or
  leave it out.
- Nothing here names the user, the machine or its network.
- The build is [xrf-build-info](../xrf-build-info/README.md)'s, and the GPU is the renderer's.
- `MachineInfo` serializes in camelCase. The `typescript-bindings` feature adds its Specta type for the frontend.
