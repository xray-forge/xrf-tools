use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ddsfile::{D3DFormat, Dds, NewD3dParams};
use xrf_error::XrfResult;
use xrf_renderer_contract::{RenderAssetSource, WeatherTextureKind};

use crate::context::gpu_context::GpuContext;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_workers::create_workers;

/// Longer than any of these loads should take, so a hung one fails rather than hangs.
const WAIT: Duration = Duration::from_secs(30);

/// A source whose first read waits for the test to let it go and answers the file as it was, four texels a side; every
/// later one answers it as it is now, eight a side.
struct ChangedSource {
  reads: AtomicUsize,
  gate: Mutex<Receiver<()>>,
  /// Told as the first read's texture is about to be handed back.
  left: Mutex<Sender<()>>,
}

impl RenderAssetSource for ChangedSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    let is_first: bool = self.reads.fetch_add(1, Ordering::AcqRel) == 0;
    let bytes: Vec<u8> = write_flat(if is_first { 4 } else { 8 });

    if is_first {
      let _ = self.gate.lock().unwrap().recv();
      let _ = self.left.lock().unwrap().send(());
    }

    Ok(Some(bytes))
  }
}

/// A source that counts its reads, and how often it was told to forget where its textures resolved.
#[derive(Default)]
struct CountingSource {
  reads: AtomicUsize,
  forgets: AtomicUsize,
}

impl RenderAssetSource for CountingSource {
  fn get_texture_scope(&self, _reference: &str) -> &str {
    "test"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    self.reads.fetch_add(1, Ordering::AcqRel);

    Ok(Some(write_flat(4)))
  }

  fn forget_textures(&self, _: &[String]) {
    self.forgets.fetch_add(1, Ordering::AcqRel);
  }
}

/// Writes a flat texture `side` texels a side.
fn write_flat(side: u32) -> Vec<u8> {
  let mut flat: Dds = Dds::new_d3d(NewD3dParams {
    width: side,
    height: side,
    depth: None,
    format: D3DFormat::DXT1,
    mipmap_levels: Some(1),
    caps2: None,
  })
  .expect("a DXT1 texture");
  let mut bytes: Vec<u8> = Vec::new();

  flat.data = vec![0; (side * side / 2) as usize];
  flat.write(&mut bytes).expect("a written texture");

  bytes
}

fn wait_until(what: &str, mut is_done: impl FnMut() -> bool) {
  let started: Instant = Instant::now();

  while !is_done() {
    assert!(started.elapsed() < WAIT, "{what}");
    std::thread::sleep(Duration::from_millis(2));
  }
}

fn get_size(cache: &mut WeatherTextureCache, context: &GpuContext) -> Option<(u32, u32)> {
  cache.update(&context.device, &context.queue);
  cache.get_upload("test", "cloud").map(|upload| upload.size)
}

#[test]
fn keeps_a_reloaded_file_over_an_earlier_read_landing_after_it() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let (open, gate) = channel();
  let (left, has_left) = channel();
  let changed: Arc<ChangedSource> = Arc::new(ChangedSource {
    reads: AtomicUsize::new(0),
    gate: Mutex::new(gate),
    left: Mutex::new(left),
  });
  let source: Arc<dyn RenderAssetSource> = Arc::clone(&changed) as Arc<dyn RenderAssetSource>;
  let mut cache: WeatherTextureCache = WeatherTextureCache::new(&context.device, &context.queue, &create_workers());

  cache.request("cloud", WeatherTextureKind::Flat, &source);
  wait_until("the first read begins", || changed.reads.load(Ordering::Acquire) == 1);

  cache.reload(&[String::from("cloud")]);
  wait_until("the changed file lands", || {
    get_size(&mut cache, &context) == Some((8, 8))
  });

  open.send(()).expect("the first read waits");
  has_left.recv_timeout(WAIT).expect("the first read ends");
  // Its texture is decoded and sent once the read hands it back.
  std::thread::sleep(Duration::from_millis(100));

  assert_eq!(get_size(&mut cache, &context), Some((8, 8)));
}

#[test]
fn reads_a_texture_once_for_each_source_however_many_ask_in_turn() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let levels: [Arc<CountingSource>; 2] = Default::default();
  let sources: [Arc<dyn RenderAssetSource>; 2] = levels
    .each_ref()
    .map(|level| Arc::clone(level) as Arc<dyn RenderAssetSource>);
  let mut cache: WeatherTextureCache = WeatherTextureCache::new(&context.device, &context.queue, &create_workers());

  for _ in 0..50 {
    for source in &sources {
      cache.request("cloud", WeatherTextureKind::Flat, source);
    }

    cache.update(&context.device, &context.queue);
  }

  // A read asked for by mistake would run before this one, which the same queue takes after it.
  cache.request("last", WeatherTextureKind::Flat, &sources[0]);
  wait_until("the last read lands", || {
    cache.update(&context.device, &context.queue);
    cache.is_up("test", "last")
  });

  assert_eq!(
    levels.each_ref().map(|level| level.reads.load(Ordering::Acquire)),
    [2, 1],
    "the first source reads both, the second the one it asked for"
  );
}

#[test]
fn holds_no_source_a_texture_was_read_from() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(CountingSource::default());
  let mut cache: WeatherTextureCache = WeatherTextureCache::new(&context.device, &context.queue, &create_workers());

  cache.request("cloud", WeatherTextureKind::Flat, &source);
  wait_until("the texture lands", || get_size(&mut cache, &context) == Some((4, 4)));
  wait_until("its load lets go of the source", || Arc::strong_count(&source) == 1);
}

#[test]
fn has_every_source_forget_a_changed_file_read_again_once() {
  let Some(context) = create_test_context("to upload to") else {
    return;
  };
  let levels: [Arc<CountingSource>; 2] = Default::default();
  let mut cache: WeatherTextureCache = WeatherTextureCache::new(&context.device, &context.queue, &create_workers());

  for level in &levels {
    let source: Arc<dyn RenderAssetSource> = Arc::clone(level) as Arc<dyn RenderAssetSource>;

    cache.request("cloud", WeatherTextureKind::Flat, &source);
  }

  let count = |counter: fn(&CountingSource) -> &AtomicUsize| {
    levels.each_ref().map(|level| counter(level).load(Ordering::Acquire))
  };

  wait_until("each source reads it", || count(|level| &level.reads) == [1, 1]);

  cache.reload(&[String::from("other")]);

  assert_eq!(count(|level| &level.forgets), [0, 0], "another file changed");

  cache.reload(&[String::from("cloud")]);
  wait_until("the changed file is read", || count(|level| &level.reads) == [1, 2]);

  assert_eq!(count(|level| &level.forgets), [1, 1]);
}
