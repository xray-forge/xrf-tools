# xrf-renderer-core

The parts of a wgpu renderer that do not depend on what it draws: no scene, view or X-Ray format. It holds:

- the **frame graph**, which culls, pools, merges and times a frame's passes;
- **allocators and scene stores** for GPU data, and helpers that report a lost or full GPU as an error, not a panic;
- **shader structs, bind groups and permutations** declared once in Rust with the derives of
  [xrf-renderer-derive](../xrf-renderer-derive/README.md), re-exported here;
- the **pipeline cache**.

It re-exports `wgpu`. [xrf-renderer](../xrf-renderer/README.md) builds the level renderer on it, and
[xrf-world](../xrf-world/README.md) allocates scene item handles with its `ProxyAllocator`.

## The frame graph

A `FrameGraph` holds a frame's passes in running order, each with the resources it reads and writes:

| Builder            | Records                                                  |
| ------------------ | -------------------------------------------------------- |
| `add_raster_pass`  | Draws into attachments; the graph opens the render pass  |
| `add_compute_pass` | Dispatches; the graph opens the compute pass             |
| `add_encoder_pass` | Commands on the encoder itself, such as copies or clears |

A resource is either a transient (`create_texture`, `create_buffer`), taken from a pool for the frame, or an import
(`import_texture`, `import_buffer`), bound when the graph executes. Compiling needs no device:

```rust
use xrf_renderer_core::{
  FrameGraph, GraphBufferAccess, GraphBufferDescriptor, GraphColorAttachment, GraphCompileOptions, GraphTextureAccess,
  GraphTextureDescriptor,
};

let mut graph = FrameGraph::new();
let scene = graph.create_texture(GraphTextureDescriptor::new_2d("scene", 1920, 1080, wgpu::TextureFormat::Rgba16Float));
let unused = graph.create_texture(GraphTextureDescriptor::new_2d("unused", 64, 64, wgpu::TextureFormat::Rgba8Unorm));
let output = graph.import_buffer(GraphBufferDescriptor::new("output", 1920 * 1080 * 8));

graph
  .add_raster_pass("opaque")
  .color(GraphColorAttachment::new(scene, wgpu::LoadOp::Clear(wgpu::Color::BLACK)))
  .record(|context| {
    let _pass = context.get_pass();
  });
graph
  .add_raster_pass("blended")
  .color(GraphColorAttachment::new(scene, wgpu::LoadOp::Load))
  .record(|_| {});
graph
  .add_raster_pass("unused")
  .color(GraphColorAttachment::new(unused, wgpu::LoadOp::Clear(wgpu::Color::BLACK)))
  .record(|_| {});
graph
  .add_encoder_pass("copy")
  .texture(scene, GraphTextureAccess::CopySource)
  .buffer(output, GraphBufferAccess::CopyDestination)
  .record(|_| {});

let compiled = graph.compile(&GraphCompileOptions::default()).unwrap();

// Nothing reads "unused", and "blended" loads what "opaque" drew into the same attachment.
assert_eq!(compiled.list_pass_names(), ["opaque", "blended", "copy"]);
assert_eq!(compiled.get_culled(), ["unused"]);
assert_eq!(compiled.get_render_pass_count(), 1);
```

Passes are never reordered. Compiling:

- **culls** every pass that has no effect. A pass survives when it is marked `keep`, is a bridge, writes an import, or
  writes something a surviving later pass reads; loading an attachment counts as a read;
- **pools** transients, so those whose lifetimes do not overlap share memory;
- **merges** consecutive raster passes into one render pass when they share a group and attachments, load all of them,
  and share no other resource that either writes;
- **splits** the frame into the encode groups started by `begin_group`.

It refuses a transient read before it is written, a raster pass whose attachments are missing, repeated or of different
sizes, and a raster pass that also accesses its own attachment, except to sample a read-only depth.

Tools for checking a frame:

- `CompiledGraph::describe` returns a `GraphReport` of the passes, resources and what was culled, merged and pooled. It
  serializes to JSON. `tag` and `tag_texture` add labels to it that the graph itself ignores.
- `GraphCompileOptions` turns culling, pooling, merging and grouping off, one at a time or all at once (`serial`), to
  find which one causes a difference.
- A **bridge** is an encoder pass that opens its own render and compute passes. The graph cannot check its declared
  accesses, so the report names it.

### Execution

`CompiledGraph::execute` records the frame and returns an `ExecutedGraph`: command buffers for one submit, and each
group's CPU time.

- `GraphRuntime` keeps what lasts between frames: the transient pool, the bind group cache, the uniform `UploadRing` and
  the `GraphTimer`.
- `GraphBindings` gives each import its resource. An unbound or mismatched import is an error.
- Groups record in parallel on rayon's pool. A pass reaches only the resources it declared, which debug builds assert.
- An encoder pass may `hand_over` command buffers recorded elsewhere, submitted right after what was recorded so far.
- If wgpu refuses any group, the whole frame is dropped with an error.
- `TransientPool` frees a buffer unused for 30 frames. It keeps up to 384 MiB of textures unused for as long, so a view
  drawn now and then finds its own again; `trim_idle` frees them sooner.

### Timing

`GraphTimer` measures each pass on the GPU, with no code in the passes. Call `request` after each submit, then `take`
for one view's mean milliseconds per pass, or `take_tagged` for every frame. `begin_owner` marks which view
(`GraphOwner::View`) the following passes belong to.

- A merged render pass is timed as one, its passes' names joined.
- The first timed frame creates the timer's three query sets, of which Apple GPUs allow a process 32.
- Without `TIMESTAMP_QUERY` nothing is timed. Without timestamps inside encoders, only render and compute passes are.
- With `xrf-profiler`'s `tracy` feature, timed passes also appear as GPU zones in a Tracy capture.

## Shader interfaces

The derive crate's README lists the attributes and has examples.

- **`ShaderStruct`** is a struct shared by a shader and Rust, whose layouts are compared at compile time. Its members
  are `ShaderType`s. `ShaderLayoutVerifier` checks one independently in a test, through naga.
- **`PassParameters`** is a pass's bind group. A builder's `parameters` declares its accesses and the recording's `bind`
  binds it. **`IncludedParameters`** is a run of bindings several of them share.
- **`UniformBinding`** binds a value from `GraphRuntime::push_uniform` at a dynamic offset, so one bind group serves
  every frame, or a value at the start of a graph buffer.
- **`BindGroupCache`** makes each struct's layout once and keeps bind groups by the identity of what they bind, dropping
  one unused for 120 frames.
- **`ShaderBindings`** gathers the WGSL bindings of every struct used with one module, and refuses two that clash.
- **`ShaderPermutation`** declares a shader's `override` constants, the only way a pipeline is given any. It switches
  code, never bindings.

`GeneratedShaderFile::format` turns such declarations into a checked-in WGSL file, which a test compares through
`xrf-testing`'s `SnapshotFile`. Run the test with `XRF_TEST_UPDATE_SNAPSHOTS=1` to rewrite a stale file.

## Pipelines

`PipelineCache` makes pipelines from hashable descriptions and keeps them, with the shader modules composed by a
`ShaderSource`. `warm` makes them ahead of use, and `invalidate_module` drops a changed module and its pipelines.

| Holder              | For a pass that                                                   |
| ------------------- | ----------------------------------------------------------------- |
| `PipelineSet<T>`    | Always draws; `refresh` remakes it and keeps the last good set    |
| `LazyPipeline<T>`   | May never draw; the first `ask` makes it                          |
| `PipelineMap<K, T>` | Draws into targets of several formats; one set per key, on demand |

After a refusal, a holder tries again only once the cache changes. An error names the module or pipeline, and
`ShaderLines` maps a line of the composed text back to its module.

**Trusted modules.** The renderer's own WGSL compiles without bounds checks or loop bounding, which is sound only while
every shader keeps to these rules:

- every loop ends;
- storage buffers are bound through descriptors the backends bound-check in hardware;
- a texture binding array is indexed only by slots the renderer handed out.

A module composed with an overridden file compiles with every check on. If it or its pipeline fails, the cache logs a
warning and uses the shipped source until the module is invalidated.

**Driver cache.** `PipelineCache::with_driver_cache` starts from the driver's data saved by `get_driver_data`, where the
device has `Features::PIPELINE_CACHE`. Data that fails its CRC32 checksum is ignored.

## GPU data

- **`SpanBuffer`** holds data that lasts and changes, as ranges (`Span`) allocated from parallel buffers (`SpanLane`)
  that grow by a GPU copy. Freed ranges keep their bytes, so `clear` one first where a shader walks the whole buffer.
- **`UploadRing`** holds one frame's values, uploaded in one write by `flush` and valid until the next.
- **`ProxyStore`** holds a scene's items of one kind as dense records behind generational handles, and `StoreMirror`
  uploads the changed ones to a GPU buffer. `ProxyAllocator` allocates handles for items made before the store holds
  them; a store takes handles from its own `add` or from an allocator, never both.

A buffer that grows is replaced, so whatever binds it compares `get_generation` and binds again.

## Devices

- Create every instance through `GpuInstances::create`, one at a time per process: a Vulkan driver may fail when two
  threads list its extensions at once, and wgpu then reports no Vulkan.
- `RenderGpu` names a GPU by its PCI vendor and device IDs, written `10de:2684` in settings. `GpuAdapters::find` returns
  that GPU's adapter where it can do the work, and `request_automatic` the instance's own pick.
- `VulkanDevices::open` opens a Vulkan device with extensions beyond wgpu's own, each group only where the adapter has
  it whole. What needs them, such as `xrf-dlss` and `xrf-reflex`, names its group and then asks the device whether it
  has it.
- `RayQueryDevice::request` starts a windowless device that traces rays in compute shaders, for tools such as
  `xray-level-compiler`. It tries D3D12 first where `dxc` names `dxcompiler.dll`, then Vulkan; on Apple platforms, Metal
  only.

## Checks

Run `cargo test --locked -p xrf-renderer-core`. The graph's compile tests need no GPU. The others open a wgpu device or
the software adapter (WARP under D3D12); without either they skip with a message, or fail where `XRF_TEST_REQUIRE_GPU`
is set, as on Windows CI.
