use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ddsfile::{D3DFormat, Dds, NewD3dParams};
use xrf_error::XrfResult;

use crate::context::gpu_context::GpuContext;
use crate::host::render_asset_source::RenderAssetSource;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::scene::texture::weather_texture_kind::WeatherTextureKind;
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
  fn get_texture_scope(&self) -> &str {
    "test"
  }

  fn read_texture(&self, _: &str) -> XrfResult<Option<Vec<u8>>> {
    let is_first: bool = self.reads.fetch_add(1, Ordering::AcqRel) == 0;
    let side: u32 = if is_first { 4 } else { 8 };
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

    if is_first {
      let _ = self.gate.lock().unwrap().recv();
      let _ = self.left.lock().unwrap().send(());
    }

    Ok(Some(bytes))
  }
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
