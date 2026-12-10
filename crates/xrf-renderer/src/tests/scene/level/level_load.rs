use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::Instant;

use crate::host::level::part::level_part::LevelPart;
use crate::host::level::part::level_parts::LevelParts;
use crate::host::render_asset_source::RenderAssetSource;
use crate::host::world::feedback::render_streaming_progress::RenderStreamingProgress;
use crate::scene::level::load::level_load::LevelLoad;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::texture_role::TextureRole;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_source::EmptySource;
use crate::tests::support::test_workers::create_workers;

// Uploads are paced by it: a model spawned into a standing level brings textures of its own, which must not be taken in
// at an opening's pace.
#[test]
fn has_stood_ready_whatever_is_asked_for_later() {
  let Some(context) = create_test_context("to ask for textures on") else {
    return;
  };
  let source: Arc<dyn RenderAssetSource> = Arc::new(EmptySource);
  let mut textures: TextureCache = TextureCache::new(&context.device, &context.queue, &create_workers());
  let mut load: LevelLoad = LevelLoad::new(Instant::now());
  let read: RenderStreamingProgress = RenderStreamingProgress {
    done: LevelPart::LOADED.into_iter().fold(LevelParts::NONE, LevelParts::with),
    ..RenderStreamingProgress::default()
  };

  load.advance(RenderStreamingProgress::default(), (0, 0), &[], &textures);
  assert!(!load.has_stood_ready(), "its parts are still read");

  load.advance(read, (0, 0), &[], &textures);
  assert!(load.has_stood_ready());

  let later: u32 = textures.request("later", TextureRole::Base, &source, &mut BTreeSet::new());

  load.advance(read, (0, 0), &[later], &textures);
  assert!(
    !load.is_ready([later], &textures),
    "the texture asked for later still loads"
  );
  assert!(load.has_stood_ready());
}
