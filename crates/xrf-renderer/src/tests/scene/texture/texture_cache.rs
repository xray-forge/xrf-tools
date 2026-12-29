use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Barrier, Mutex};
use std::time::{Duration, Instant};

use ddsfile::{Caps2, D3DFormat, Dds, NewD3dParams};
use xrf_cache::{DerivedDataCache, DerivedDataKey};
use xrf_collections::{BTreeSet, HashMap, HashSet};
use xrf_error::{XrfError, XrfResult};
use xrf_job::testing::{TEST_WORKER_NAME, create_test_pool};
use xrf_renderer_contract::{RenderAssetSource, RenderTextureFiltering, RenderTextureGroup, RenderTextureState};
use xrf_streaming::{LoadHandle, LoadPriority, LoadWorkers, StreamingPriority};

use crate::context::gpu_context::GpuContext;
use crate::scene::streaming_pool::StreamingPool;
use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::diffuse_alpha::DiffuseAlpha;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_textures::update_textures;
use crate::tests::support::test_workers::create_workers;

/// Longer than any load should take, even with several suites on the machine, so a hung load fails the test.
const WAIT: Duration = Duration::from_secs(30);

/// Time allowed for a read that should not come; such a wait always runs to its end.
const QUIET: Duration = Duration::from_secs(5);

struct GatedSource {
  gate: Mutex<Receiver<()>>,
}

impl RenderAssetSource for GatedSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    if reference == "slow" {
      let _ = self.gate.lock().unwrap().recv();

      return Err(XrfError::not_found("too late"));
    }

    Ok(None)
  }
}

fn create_source() -> (Arc<dyn RenderAssetSource>, Sender<()>) {
  let (open, gate) = channel();

  (Arc::new(GatedSource { gate: Mutex::new(gate) }), open)
}

fn settle(cache: &mut TextureCache, context: &GpuContext, slot: u32) -> RenderTextureState {
  let started: Instant = Instant::now();

  loop {
    update_textures(cache, context);

    let state: RenderTextureState = cache.describe(&[slot], RenderTextureGroup::Surfaces).remove(0).state;

    if state != RenderTextureState::Loading || started.elapsed() > WAIT {
      return state;
    }

    std::thread::sleep(Duration::from_millis(5));
  }
}

struct CubeSource;

impl RenderAssetSource for CubeSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    let mut cube: Dds = Dds::new_d3d(NewD3dParams {
      width: 4,
      height: 4,
      depth: None,
      format: D3DFormat::DXT1,
      mipmap_levels: Some(1),
      caps2: Some(Caps2::CUBEMAP | Caps2::CUBEMAP_ALLFACES),
    })
    .expect("a DXT1 cube");
    let mut bytes: Vec<u8> = Vec::new();

    // One 4x4 block of BC1 a face.
    cube.data = vec![0; 6 * 8];
    cube.write(&mut bytes).expect("a written cube");

    Ok(Some(bytes))
  }
}

// Returns a DXT1 texture with blue in its endpoints for `blue`, and one without for any other reference.
struct DistortionSource;

impl RenderAssetSource for DistortionSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    let mut flat: Dds = Dds::new_d3d(NewD3dParams {
      width: 4,
      height: 4,
      depth: None,
      format: D3DFormat::DXT1,
      mipmap_levels: Some(1),
      caps2: None,
    })
    .expect("a DXT1 texture");
    let mut bytes: Vec<u8> = Vec::new();
    let first: u16 = if reference == "blue" { 0x001f } else { 0xf800 };

    flat.data = [first.to_le_bytes().as_slice(), &[0; 6]].concat();
    flat.write(&mut bytes).expect("a written texture");

    Ok(Some(bytes))
  }
}

struct SequenceSource;

impl RenderAssetSource for SequenceSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    if reference == r"fx\anim_02" {
      return Ok(None);
    }

    let mut flat: Dds = Dds::new_d3d(NewD3dParams {
      width: 8,
      height: 8,
      depth: None,
      format: D3DFormat::DXT1,
      mipmap_levels: Some(2),
      caps2: None,
    })
    .expect("a DXT1 texture");
    let mut bytes: Vec<u8> = Vec::new();

    // Four blocks at the top level, one below.
    flat.data = vec![0; 5 * 8];
    flat.write(&mut bytes).expect("a written texture");

    Ok(Some(bytes))
  }

  fn read_texture_sequence(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok((reference == "anim").then(|| b"10\r\nfx\\anim_01\r\nfx\\anim_02\r\nfx\\anim_03.tga\r\n".to_vec()))
  }
}

#[test]
fn plays_a_sequence_into_its_slot_by_the_frames_clock() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(SequenceSource);
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let anim: u32 = cache.request("anim", TextureRole::Base, &source, &mut BTreeSet::new());
  let still: u32 = cache.request("still", TextureRole::Base, &source, &mut BTreeSet::new());

  for slot in [anim, still] {
    assert!(matches!(
      settle(&mut cache, &context, slot),
      RenderTextureState::Loaded {
        width: 8,
        levels: 2,
        ..
      }
    ));
  }

  assert_eq!(cache.get_sequence_frame(anim), Some(0));
  assert_eq!(cache.get_sequence_frame(still), None);

  // Two of three frames remain, a tenth of a second each: 250 ms in shows the first again, 150 ms the second.
  for (elapsed, frame) in [(150, 1), (250, 0), (199, 1)] {
    let mut encoder: wgpu::CommandEncoder = context.device.create_command_encoder(&Default::default());

    cache.play(
      &mut encoder,
      cache.get_sequences_start() + Duration::from_millis(elapsed),
    );
    context.queue.submit([encoder.finish()]);

    assert_eq!(cache.get_sequence_frame(anim), Some(frame), "at {elapsed} ms");
  }

  cache.retain(&HashSet::from([still]), &mut StreamingPool::new("textures"), true);

  assert_eq!(cache.get_sequence_frame(anim), None);
}

#[test]
fn holds_a_sequence_once_for_every_role_and_spelling() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(SequenceSource);
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut request = |reference: &str, role: TextureRole| cache.request(reference, role, &source, &mut BTreeSet::new());
  let anim: u32 = request("anim", TextureRole::Base);

  assert_eq!(request("anim", TextureRole::BlendedBase), anim);
  assert_eq!(request("anim", TextureRole::CutOutBase), anim);

  let still: u32 = request("still", TextureRole::Base);

  assert_eq!(request("still.tga", TextureRole::Base), still);
  assert_ne!(
    request("still", TextureRole::CutOutBase),
    still,
    "a texture rebuilt for its alpha is another one"
  );
}

#[test]
fn frees_an_expired_texture_once_unsampled_though_its_pool_has_room() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(SequenceSource);
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut pool: StreamingPool = StreamingPool::new("textures");
  let slots: [u32; 3] =
    ["kept", "gone", "shared"].map(|name| cache.request(name, TextureRole::Base, &source, &mut BTreeSet::new()));
  let [_, gone, shared] = slots;

  for slot in slots {
    settle(&mut cache, &context, slot);
  }

  let bytes: u64 = cache.count_bytes([gone]);

  assert_eq!(cache.count_held(), bytes * 3);

  cache.expire([gone, shared]);
  cache.retain(&HashSet::from([shared]), &mut pool, false);

  assert_eq!(cache.count_held(), bytes * 2);

  cache.retain(&HashSet::new(), &mut pool, false);

  assert_eq!(cache.count_held(), bytes * 2, "sampled since, it no longer expires");
}

// A sequence of solid frames cuts no texel, so it is drawn as shipped, and the cache keeps an empty entry, not a
// rebuilt texture twice its size.
#[test]
fn reads_a_cut_out_diffuse_as_shipped_where_it_plays_or_cuts_nothing() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let derived_data: Arc<MemoryCache> = Arc::default();
  let source: Arc<dyn RenderAssetSource> = Arc::new(SequenceSource);
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers())
    .with_derived_data_cache(Some(Arc::clone(&derived_data) as Arc<dyn DerivedDataCache>));
  let anim: u32 = cache.request("anim", TextureRole::CutOutBase, &source, &mut BTreeSet::new());
  let still: u32 = cache.request("still", TextureRole::CutOutBase, &source, &mut BTreeSet::new());

  for slot in [anim, still] {
    assert!(matches!(
      settle(&mut cache, &context, slot),
      RenderTextureState::Loaded {
        width: 8,
        levels: 2,
        is_expanded: false,
        ..
      }
    ));
  }

  assert_eq!(cache.get_sequence_frame(anim), Some(0));

  let file: Vec<u8> = SequenceSource
    .read_texture("still")
    .expect("a read texture")
    .expect("a texture");

  assert_eq!(
    derived_data.get(DecodedTexture::get_cached_diffuse_key(&file, 0, DiffuseAlpha::CutOut)),
    Some(Vec::new())
  );
}

#[test]
fn tells_a_distortion_map_without_blue_once_it_is_up() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(DistortionSource);
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let plain: u32 = cache.request("plain", TextureRole::Distortion, &source, &mut BTreeSet::new());
  let blue: u32 = cache.request("blue", TextureRole::Distortion, &source, &mut BTreeSet::new());
  let detail: u32 = cache.request("detail", TextureRole::Detail, &source, &mut BTreeSet::new());

  assert!(!cache.is_blue_free(plain));

  for slot in [plain, blue, detail] {
    assert!(matches!(
      settle(&mut cache, &context, slot),
      RenderTextureState::Loaded { .. }
    ));
  }

  assert!(cache.is_blue_free(plain));
  assert!(!cache.is_blue_free(blue));
  assert!(!cache.is_blue_free(detail));
  assert!(!cache.is_blue_free(TextureCache::MISSING_SLOT));
}

// The bindless array holds only flat textures, so a cube is refused.
#[test]
fn refuses_a_cube_named_as_a_level_texture() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(CubeSource);
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let slot: u32 = cache.request("sky", TextureRole::Base, &source, &mut BTreeSet::new());

  assert!(matches!(
    settle(&mut cache, &context, slot),
    RenderTextureState::Failed { reason } if reason.contains("a cube map")
  ));
}

#[test]
fn a_slot_no_scene_samples_is_freed_and_taken_by_the_next_texture() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let (source, _open) = create_source();
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut sampled: BTreeSet<u32> = BTreeSet::new();
  let kept: u32 = cache.request("kept", TextureRole::Base, &source, &mut sampled);
  let dropped: u32 = cache.request("dropped", TextureRole::Base, &source, &mut BTreeSet::new());

  assert_eq!(
    cache.request("", TextureRole::Base, &source, &mut sampled),
    TextureCache::MISSING_SLOT
  );
  assert_eq!(
    sampled,
    BTreeSet::from([kept]),
    "a slot handed out is noted, none is not"
  );

  cache.retain(
    &sampled.into_iter().collect::<HashSet<u32>>(),
    &mut StreamingPool::new("textures"),
    true,
  );

  assert_eq!(
    cache.request("kept", TextureRole::Base, &source, &mut BTreeSet::new()),
    kept
  );
  assert_eq!(
    cache.request("next", TextureRole::Base, &source, &mut BTreeSet::new()),
    dropped
  );
  assert_ne!(
    cache.request("after", TextureRole::Base, &source, &mut BTreeSet::new()),
    dropped
  );
}

#[test]
fn a_load_landing_after_its_slot_was_freed_is_not_drawn_in_the_slots_next_texture() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let (source, open) = create_source();
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let slow: u32 = cache.request("slow", TextureRole::Base, &source, &mut BTreeSet::new());

  cache.retain(&HashSet::new(), &mut StreamingPool::new("textures"), true);

  let fast: u32 = cache.request("fast", TextureRole::Base, &source, &mut BTreeSet::new());

  assert_eq!(fast, slow);
  assert_eq!(settle(&mut cache, &context, fast), RenderTextureState::Missing);

  open.send(()).unwrap();
  std::thread::sleep(Duration::from_millis(50));
  update_textures(&mut cache, &context);

  assert_eq!(
    cache.describe(&[fast], RenderTextureGroup::Surfaces).remove(0).state,
    RenderTextureState::Missing
  );
}

struct ThreadTellingSource {
  told: Mutex<Sender<String>>,
}

impl RenderAssetSource for ThreadTellingSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    let name: String = std::thread::current().name().unwrap_or_default().to_owned();
    let _ = self.told.lock().unwrap().send(name);

    Ok(None)
  }
}

// A read on rayon's global pool would add a pool the size of the machine beside the application's.
#[test]
fn reads_a_texture_on_the_pool_it_was_handed() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let (told, heard) = channel();
  let source: Arc<dyn RenderAssetSource> = Arc::new(ThreadTellingSource { told: Mutex::new(told) });
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());

  cache.request("any", TextureRole::Base, &source, &mut BTreeSet::new());
  update_textures(&mut cache, &context);

  let thread: String = heard.recv_timeout(WAIT).expect("The texture is read");

  assert!(thread.starts_with(TEST_WORKER_NAME), "read on '{thread}'");
}

struct ReadTellingSource {
  told: Mutex<Sender<String>>,
}

impl RenderAssetSource for ReadTellingSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    let _ = self.told.lock().unwrap().send(reference.to_owned());

    Ok(None)
  }
}

/// The pool is handed two loads at once, one running and one waiting, so both are taken here; otherwise the first load
/// submitted could start ahead of a more urgent one.
fn hold(workers: &LoadWorkers) -> Sender<()> {
  let (open, gate) = channel::<()>();

  workers.submit(LoadPriority::Critical, move || {
    let _ = gate.recv_timeout(WAIT);
  });
  workers.submit(LoadPriority::Critical, || {});

  open
}

// Terrain heights take longest, so they start ahead of every other queued texture.
#[test]
fn starts_a_terrains_heights_ahead_of_the_loads_queued_before_them() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let (told, heard) = channel();
  let source: Arc<dyn RenderAssetSource> = Arc::new(ReadTellingSource { told: Mutex::new(told) });
  let workers: LoadWorkers = LoadWorkers::new(Arc::new(create_test_pool(1)));
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &workers);
  let open: Sender<()> = hold(&workers);

  cache.want_heights();

  for (reference, role) in [
    ("first", TextureRole::Base),
    ("second", TextureRole::Base),
    ("terrain_height", TextureRole::TerrainHeight),
  ] {
    cache.request(reference, role, &source, &mut BTreeSet::new());
  }

  drop(open);

  // A terrain's heights read its bump besides its own file.
  let reads: Vec<String> = (0..4)
    .map(|_| heard.recv_timeout(WAIT).expect("a texture is read"))
    .collect();
  let position = |name: &str| reads.iter().position(|read| read.starts_with(name)).expect("read");

  assert!(position("terrain") < position("first"), "read in the order {reads:?}");
}

// A texture queued for a scene in the background moves ahead once a shown scene asks for it.
#[test]
fn moves_a_texture_still_loading_for_a_scene_behind_under_a_scene_ahead_asking_for_it() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let (told, heard) = channel();
  let source: Arc<dyn RenderAssetSource> = Arc::new(ReadTellingSource { told: Mutex::new(told) });
  let workers: LoadWorkers = LoadWorkers::new(Arc::new(create_test_pool(1)));
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &workers);
  let handle: LoadHandle = workers.create_handle();
  let behind: LoadWorkers = workers.with_handle(&handle);
  let open: Sender<()> = hold(&workers);

  handle.set_priority(StreamingPriority::Low);
  cache.ask_as(&behind, |cache| {
    for reference in ["first", "second", "third"] {
      cache.request(reference, TextureRole::Base, &source, &mut BTreeSet::new());
    }
  });
  cache.ask_as(&workers, |cache| {
    cache.request("third", TextureRole::Base, &source, &mut BTreeSet::new());
  });

  drop(open);

  let reads: Vec<String> = (0..3)
    .map(|_| heard.recv_timeout(WAIT).expect("a texture is read"))
    .collect();

  assert_eq!(
    reads,
    ["third", "first", "second"],
    "the texture asked for ahead is read before those still queued behind, once"
  );
  assert!(
    heard.recv_timeout(QUIET / 5).is_err(),
    "the load moved ahead is not read again"
  );
}

struct CountingSource {
  reads: Mutex<usize>,
  forgotten: Mutex<Vec<String>>,
  stamp: u64,
}

impl CountingSource {
  fn new(stamp: u64) -> Arc<Self> {
    Arc::new(Self {
      reads: Mutex::new(0),
      forgotten: Mutex::new(Vec::new()),
      stamp,
    })
  }

  fn get_reads(&self) -> usize {
    *self.reads.lock().unwrap()
  }
}

impl RenderAssetSource for CountingSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    *self.reads.lock().unwrap() += 1;

    Ok(None)
  }

  fn forget_textures(&self, names: &[String]) {
    self.forgotten.lock().unwrap().extend_from_slice(names);
  }

  fn get_texture_stamp(&self, _: &str) -> Option<u64> {
    Some(self.stamp)
  }
}

fn wait_reads(
  cache: &mut TextureCache,
  context: &GpuContext,
  reads: &dyn Fn() -> usize,
  count: usize,
  within: Duration,
) -> usize {
  let started: Instant = Instant::now();

  while reads() < count && started.elapsed() < within {
    std::thread::sleep(Duration::from_millis(5));
  }

  // A read past the count would arrive within this time too.
  std::thread::sleep(Duration::from_millis(100));
  update_textures(cache, context);

  reads()
}

#[test]
fn reloads_a_texture_by_its_file_name_and_its_source_forgets_it() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let counting: Arc<CountingSource> = CountingSource::new(1);
  let source: Arc<dyn RenderAssetSource> = Arc::clone(&counting) as Arc<dyn RenderAssetSource>;
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let slot: u32 = cache.request(r"ston\Ston_01", TextureRole::Base, &source, &mut BTreeSet::new());
  let reads = || counting.get_reads();

  assert_eq!(settle(&mut cache, &context, slot), RenderTextureState::Missing);
  assert_eq!(wait_reads(&mut cache, &context, &reads, 1, WAIT), 1);

  cache.reload(&[String::from("other")]);
  assert_eq!(wait_reads(&mut cache, &context, &reads, 2, QUIET), 1);

  cache.reload(&[String::from("ston_01")]);
  assert_eq!(wait_reads(&mut cache, &context, &reads, 2, WAIT), 2);
  assert_eq!(*counting.forgotten.lock().unwrap(), vec![String::from("ston_01")]);
}

#[test]
fn reloads_a_texture_a_reopened_source_finds_changed_on_disk() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let first: Arc<CountingSource> = CountingSource::new(1);
  let same: Arc<CountingSource> = CountingSource::new(1);
  let changed: Arc<CountingSource> = CountingSource::new(2);
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let slot: u32 = cache.request(
    "ston_01",
    TextureRole::Base,
    &(Arc::clone(&first) as Arc<dyn RenderAssetSource>),
    &mut BTreeSet::new(),
  );

  assert_eq!(settle(&mut cache, &context, slot), RenderTextureState::Missing);

  // Requested by a source opened since, a texture is read again only if its file's stamp changed.
  cache.request(
    "ston_01",
    TextureRole::Base,
    &(Arc::clone(&same) as Arc<dyn RenderAssetSource>),
    &mut BTreeSet::new(),
  );
  assert_eq!(wait_reads(&mut cache, &context, &|| same.get_reads(), 1, QUIET), 0);

  cache.request(
    "ston_01",
    TextureRole::Base,
    &(Arc::clone(&changed) as Arc<dyn RenderAssetSource>),
    &mut BTreeSet::new(),
  );
  assert_eq!(wait_reads(&mut cache, &context, &|| changed.get_reads(), 1, WAIT), 1);
}

struct BreakingSource {
  is_broken: AtomicBool,
}

impl RenderAssetSource for BreakingSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    if self.is_broken.load(Ordering::Acquire) {
      return Err(XrfError::invalid("broken"));
    }

    DistortionSource.read_texture(reference)
  }
}

#[test]
fn lets_go_of_what_a_slot_showed_once_its_changed_file_cannot_be_read() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let breaking: Arc<BreakingSource> = Arc::new(BreakingSource {
    is_broken: AtomicBool::new(false),
  });
  let source: Arc<dyn RenderAssetSource> = Arc::clone(&breaking) as Arc<dyn RenderAssetSource>;
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let slot: u32 = cache.request("ston_bump", TextureRole::Bump, &source, &mut BTreeSet::new());

  assert!(matches!(
    settle(&mut cache, &context, slot),
    RenderTextureState::Loaded { .. }
  ));

  let shown: wgpu::BindGroup = cache.get_bind_group(None).clone();

  breaking.is_broken.store(true, Ordering::Release);
  cache.reload(&[String::from("ston_bump")]);

  let started: Instant = Instant::now();

  while !matches!(settle(&mut cache, &context, slot), RenderTextureState::Failed { .. }) {
    assert!(started.elapsed() < WAIT, "the broken file is read");
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_ne!(*cache.get_bind_group(None), shown, "the neutral takes the slot");
}

#[test]
fn loads_a_texture_a_reopened_source_finds_where_none_was() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let (without, _open) = create_source();
  let with: Arc<CountingSource> = CountingSource::new(1);
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let slot: u32 = cache.request("ston_01", TextureRole::Base, &without, &mut BTreeSet::new());

  assert_eq!(settle(&mut cache, &context, slot), RenderTextureState::Missing);

  cache.request(
    "ston_01",
    TextureRole::Base,
    &(Arc::clone(&with) as Arc<dyn RenderAssetSource>),
    &mut BTreeSet::new(),
  );
  assert_eq!(wait_reads(&mut cache, &context, &|| with.get_reads(), 1, WAIT), 1);
}

// A scene requests all its textures at once, so one closed early leaves most of them queued.
#[test]
fn reads_nothing_queued_for_a_slot_freed_before_its_load_started() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let workers: LoadWorkers = create_workers();
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &workers);
  let source: Arc<CountingSource> = CountingSource::new(1);
  let asset_source: Arc<dyn RenderAssetSource> = Arc::<CountingSource>::clone(&source);
  let gate: Arc<Barrier> = Arc::new(Barrier::new(workers.get_width() + 1));

  for _ in 0..workers.get_width() {
    let gate: Arc<Barrier> = Arc::clone(&gate);

    workers.get_pool().spawn(move || {
      gate.wait();
    });
  }

  for index in 0..8 {
    cache.request(
      &format!("closed_{index}"),
      TextureRole::Base,
      &asset_source,
      &mut BTreeSet::new(),
    );
  }

  cache.retain(&HashSet::default(), &mut StreamingPool::new("textures"), true);

  // Takes one of the freed slots, and is read after everything queued before it.
  cache.request("open", TextureRole::Base, &asset_source, &mut BTreeSet::new());
  gate.wait();

  assert_eq!(wait_reads(&mut cache, &context, &|| source.get_reads(), 1, WAIT), 1);
}

struct DetailedSource {
  lod: Option<u32>,
}

impl RenderAssetSource for DetailedSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn get_texture_lod(&self) -> Option<u32> {
    self.lod
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    let mut texture: Dds = Dds::new_d3d(NewD3dParams {
      width: 16,
      height: 16,
      depth: None,
      format: D3DFormat::DXT1,
      mipmap_levels: Some(3),
      caps2: None,
    })
    .expect("a DXT1 texture");
    let mut bytes: Vec<u8> = Vec::new();

    // Sixteen blocks at the top level, then four and one.
    texture.data = vec![0; 21 * 8];
    texture.write(&mut bytes).expect("a written texture");

    Ok(Some(bytes))
  }
}

// An icon's model and the level may show one texture at once, each at its own level of detail.
#[test]
fn loads_a_texture_apart_for_a_source_with_a_detail_of_its_own() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let following: Arc<dyn RenderAssetSource> = Arc::new(DetailedSource { lod: None });
  let full: Arc<dyn RenderAssetSource> = Arc::new(DetailedSource { lod: Some(0) });
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let request = |cache: &mut TextureCache, source: &Arc<dyn RenderAssetSource>| -> u32 {
    cache.request("wpn", TextureRole::Base, source, &mut BTreeSet::new())
  };
  let width = |cache: &mut TextureCache, slot: u32| -> u32 {
    match settle(cache, &context, slot) {
      RenderTextureState::Loaded { width, .. } => width,
      state => panic!("the texture is {state:?}"),
    }
  };

  cache.set_lod(4);

  let level: u32 = request(&mut cache, &following);
  let icon: u32 = request(&mut cache, &full);

  assert_ne!(level, icon);
  assert_eq!((width(&mut cache, level), width(&mut cache, icon)), (4, 16));

  // Each is found again, and freeing one leaves the other.
  assert_eq!(request(&mut cache, &full), icon);
  cache.retain(&HashSet::from_iter([level]), &mut StreamingPool::new("textures"), true);
  assert_eq!(request(&mut cache, &following), level);
}

// A texture counts its levels' bytes in whole blocks once uploaded, and nothing once its slot is freed.
#[test]
fn counts_the_bytes_an_uploaded_texture_holds() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(DetailedSource { lod: Some(0) });
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let slot: u32 = cache.request("wpn", TextureRole::Base, &source, &mut BTreeSet::new());

  assert_eq!(cache.count_bytes([slot]), 0, "loading");
  assert!(matches!(
    settle(&mut cache, &context, slot),
    RenderTextureState::Loaded { .. }
  ));
  // Sixteen, four and one DXT1 blocks of eight bytes.
  assert_eq!(cache.count_bytes([slot, TextureCache::MISSING_SLOT]), 21 * 8);

  cache.retain(&HashSet::new(), &mut StreamingPool::new("textures"), true);

  assert_eq!(cache.count_bytes([slot]), 0, "freed");
}

// An unsampled texture stays uploaded while its pool holds it, and the same reference takes it back.
#[test]
fn keeps_a_released_texture_within_its_pool_for_one_asked_again() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(DetailedSource { lod: Some(0) });
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut pool: StreamingPool = StreamingPool::new("textures");
  let slot: u32 = cache.request("wpn", TextureRole::Base, &source, &mut BTreeSet::new());

  settle(&mut cache, &context, slot);
  pool.resize(21 * 8);
  cache.retain(&HashSet::new(), &mut pool, false);

  assert_eq!(cache.count_bytes([slot]), 21 * 8, "released, within the pool");
  assert_eq!(
    cache.request("wpn", TextureRole::Base, &source, &mut BTreeSet::new()),
    slot,
    "asked again"
  );

  pool.resize(21 * 8 - 1);
  cache.retain(&HashSet::from([slot]), &mut pool, false);

  assert_eq!(cache.count_bytes([slot]), 21 * 8, "sampled, past the pool");

  cache.retain(&HashSet::new(), &mut pool, false);

  assert_eq!(cache.count_bytes([slot]), 0, "released, past the pool");
}

#[test]
fn binds_its_textures_with_each_filtering_asked_for() {
  use RenderTextureFiltering::{Anisotropic2, Anisotropic8, Anisotropic16};

  let Some(context) = create_test_context("to bind on") else {
    return;
  };
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());

  cache.set_filterings(
    &context.device,
    Anisotropic2,
    [Anisotropic16, Anisotropic2, Anisotropic16],
  );

  let own: wgpu::BindGroup = cache.get_bind_group(None).clone();
  let icon: wgpu::BindGroup = cache.get_bind_group(Some(Anisotropic16)).clone();

  assert_ne!(own, icon);
  assert_eq!(*cache.get_bind_group(Some(Anisotropic2)), own);
  assert_eq!(*cache.get_bind_group(Some(Anisotropic8)), own, "one nothing asked for");

  // Requested each frame; existing bindings stay as a picture starts or ends.
  cache.set_filterings(&context.device, Anisotropic2, [Anisotropic16]);
  assert_eq!(*cache.get_bind_group(Some(Anisotropic16)), icon);
  cache.set_filterings(&context.device, Anisotropic2, []);
  assert_eq!(*cache.get_bind_group(None), own);
  assert_eq!(*cache.get_bind_group(Some(Anisotropic16)), own);
}

struct LevelSource {
  level: &'static str,
  beside: &'static [&'static str],
}

impl RenderAssetSource for LevelSource {
  fn get_texture_scope(&self, reference: &str) -> &str {
    if self.beside.contains(&reference) {
      self.level
    } else {
      "shared"
    }
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok(None)
  }
}

// Two open levels load a shared file once, and keep apart the files each holds itself.
#[test]
fn shares_a_slot_between_levels_reading_the_same_file() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let zaton: Arc<dyn RenderAssetSource> = Arc::new(LevelSource {
    level: "zaton",
    beside: &["map", "rock_bump"],
  });
  let jupiter: Arc<dyn RenderAssetSource> = Arc::new(LevelSource {
    level: "jupiter",
    beside: &["map"],
  });
  let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut request = |source: &Arc<dyn RenderAssetSource>, reference: &str, role: TextureRole| -> u32 {
    cache.request(reference, role, source, &mut BTreeSet::new())
  };

  assert_eq!(
    request(&zaton, "wood", TextureRole::Base),
    request(&jupiter, "wood", TextureRole::Base)
  );
  assert_ne!(
    request(&zaton, "map", TextureRole::Base),
    request(&jupiter, "map", TextureRole::Base)
  );
  // Heights integrated from a level's own bump belong to that level alone.
  assert_ne!(
    request(&zaton, "rock_height", TextureRole::TerrainHeight),
    request(&jupiter, "rock_height", TextureRole::TerrainHeight)
  );
  assert_eq!(
    request(&zaton, "sand_height", TextureRole::TerrainHeight),
    request(&jupiter, "sand_height", TextureRole::TerrainHeight)
  );
}

struct BumpSource;

impl BumpSource {
  fn create_bump() -> Vec<u8> {
    let mut bump: Dds = Dds::new_d3d(NewD3dParams {
      width: 8,
      height: 8,
      depth: None,
      format: D3DFormat::A8R8G8B8,
      mipmap_levels: Some(1),
      caps2: None,
    })
    .expect("an 8 by 8 bump");
    let mut bytes: Vec<u8> = Vec::new();

    bump.data = [128, 255, 128, 128].repeat(64);
    bump.write(&mut bytes).expect("a written bump");

    bytes
  }
}

impl RenderAssetSource for BumpSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, reference: &str) -> XrfResult<Option<Vec<u8>>> {
    Ok((reference == "rock_bump").then(Self::create_bump))
  }
}

#[derive(Default)]
struct MemoryCache {
  entries: Mutex<HashMap<DerivedDataKey, Vec<u8>>>,
  refused: Mutex<Vec<DerivedDataKey>>,
}

impl DerivedDataCache for MemoryCache {
  fn get(&self, key: DerivedDataKey) -> Option<Vec<u8>> {
    self.entries.lock().unwrap().get(&key).cloned()
  }

  fn refuse(&self, key: DerivedDataKey) {
    self.refused.lock().unwrap().push(key);
  }

  fn note_derived(&self, _key: DerivedDataKey, _elapsed: Duration) {}

  fn put(&self, key: DerivedDataKey, bytes: &[u8]) {
    self.entries.lock().unwrap().insert(key, bytes.to_vec());
  }
}

// Heights integrated from a bump are cached under the bump's content; an entry that cannot be read is integrated again
// and replaced.
#[test]
fn keeps_a_terrains_integrated_heights_for_the_next_run() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let cache: Arc<MemoryCache> = Arc::default();
  let source: Arc<dyn RenderAssetSource> = Arc::new(BumpSource);
  let key: DerivedDataKey = DecodedTexture::get_cached_height_key(&BumpSource::create_bump(), 0);
  let load = || -> (u32, u32) {
    let mut cache: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers())
      .with_derived_data_cache(Some(Arc::clone(&cache) as Arc<dyn DerivedDataCache>));

    cache.want_heights();

    let slot: u32 = cache.request("rock_height", TextureRole::TerrainHeight, &source, &mut BTreeSet::new());

    match settle(&mut cache, &context, slot) {
      RenderTextureState::Loaded { width, levels, .. } => (width, levels),
      other => panic!("heights not loaded: {other:?}"),
    }
  };
  let kept_width = |cache: &MemoryCache| {
    cache
      .get(key)
      .and_then(|bytes| DecodedTexture::from_cached_height(&bytes))
      .map(|kept| kept.width)
  };

  assert_eq!(load(), (8, 4));
  assert_eq!(kept_width(&cache), Some(8));

  cache.put(
    key,
    &DecodedTexture::from_heights(2, 2, vec![0.5; 4]).to_cached_height(),
  );
  assert_eq!(load(), (2, 2), "the kept heights, not integrated again");
  assert!(cache.refused.lock().unwrap().is_empty());

  cache.put(key, &[0; 3]);
  assert_eq!(load(), (8, 4));
  assert_eq!(kept_width(&cache), Some(8));
  assert_eq!(*cache.refused.lock().unwrap(), [key]);
}
