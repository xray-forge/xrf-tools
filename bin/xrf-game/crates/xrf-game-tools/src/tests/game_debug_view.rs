use xrf_collections::BTreeSet;
use xrf_renderer_contract::RenderDebugView;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// Every renderer debug view as its type lists them. `game_view` matches each without a wildcard, so a new renderer
/// view fails this build until it is listed and mapped.
const RENDER_VIEWS: [RenderDebugView; 37] = [
  RenderDebugView::Final,
  RenderDebugView::Albedo,
  RenderDebugView::Gloss,
  RenderDebugView::Normal,
  RenderDebugView::Hemi,
  RenderDebugView::Sun,
  RenderDebugView::Material,
  RenderDebugView::Depth,
  RenderDebugView::Light,
  RenderDebugView::AmbientOcclusion,
  RenderDebugView::MotionVectors,
  RenderDebugView::IndirectLight,
  RenderDebugView::Reflections,
  RenderDebugView::ReflectionEnds,
  RenderDebugView::Parallax,
  RenderDebugView::NormalMaps,
  RenderDebugView::HeightMaps,
  RenderDebugView::Luminance,
  RenderDebugView::AlbedoRange,
  RenderDebugView::Overdraw,
  RenderDebugView::QuadOverdraw,
  RenderDebugView::Cascades,
  RenderDebugView::LightsPerCluster,
  RenderDebugView::SampledMip,
  RenderDebugView::Specular,
  RenderDebugView::DetailSun,
  RenderDebugView::DetailHemi,
  RenderDebugView::DetailLight,
  RenderDebugView::AiHighCover,
  RenderDebugView::AiLowCover,
  RenderDebugView::AiLinks,
  RenderDebugView::GBufferFlags,
  RenderDebugView::FsrMasks,
  RenderDebugView::FsrHistoryTrust,
  RenderDebugView::FsrLocks,
  RenderDebugView::FsrLumaInstability,
  RenderDebugView::FsrFrameShare,
];

/// Returns the game view of renderer `view`; `None` for upscaler views the game does not offer.
fn game_view(view: RenderDebugView) -> Option<GameDebugView> {
  Some(match view {
    RenderDebugView::Final => GameDebugView::Final,
    RenderDebugView::Albedo => GameDebugView::Albedo,
    RenderDebugView::Gloss => GameDebugView::Gloss,
    RenderDebugView::Normal => GameDebugView::Normals,
    RenderDebugView::Hemi => GameDebugView::Hemi,
    RenderDebugView::Sun => GameDebugView::Sun,
    RenderDebugView::Material => GameDebugView::Material,
    RenderDebugView::Depth => GameDebugView::Depth,
    RenderDebugView::Light => GameDebugView::Light,
    RenderDebugView::AmbientOcclusion => GameDebugView::AmbientOcclusion,
    RenderDebugView::MotionVectors => GameDebugView::MotionVectors,
    RenderDebugView::IndirectLight => GameDebugView::IndirectLight,
    RenderDebugView::Reflections => GameDebugView::Reflections,
    RenderDebugView::ReflectionEnds => GameDebugView::ReflectionEnds,
    RenderDebugView::Parallax => GameDebugView::Parallax,
    RenderDebugView::NormalMaps => GameDebugView::NormalMaps,
    RenderDebugView::HeightMaps => GameDebugView::HeightMaps,
    RenderDebugView::Luminance => GameDebugView::Luminance,
    RenderDebugView::AlbedoRange => GameDebugView::AlbedoRange,
    RenderDebugView::Overdraw => GameDebugView::Overdraw,
    RenderDebugView::QuadOverdraw => GameDebugView::QuadOverdraw,
    RenderDebugView::Cascades => GameDebugView::Cascades,
    RenderDebugView::LightsPerCluster => GameDebugView::LightsPerCluster,
    RenderDebugView::SampledMip => GameDebugView::SampledMip,
    RenderDebugView::Specular => GameDebugView::Specular,
    RenderDebugView::DetailSun => GameDebugView::DetailSun,
    RenderDebugView::DetailHemi => GameDebugView::DetailHemi,
    RenderDebugView::DetailLight => GameDebugView::DetailLight,
    RenderDebugView::AiHighCover => GameDebugView::AiHighCover,
    RenderDebugView::AiLowCover => GameDebugView::AiLowCover,
    RenderDebugView::AiLinks => GameDebugView::AiLinks,
    RenderDebugView::GBufferFlags => GameDebugView::GBufferFlags,
    RenderDebugView::FsrMasks
    | RenderDebugView::FsrHistoryTrust
    | RenderDebugView::FsrLocks
    | RenderDebugView::FsrLumaInstability
    | RenderDebugView::FsrFrameShare => return None,
  })
}

#[test]
fn lists_every_view_the_renderer_draws_but_the_upscalers_each_by_a_name_of_its_own() {
  let listed: Vec<GameDebugView> = RENDER_VIEWS.into_iter().filter_map(game_view).collect();

  for (render, view) in RENDER_VIEWS
    .into_iter()
    .filter_map(|render| game_view(render).map(|view| (render, view)))
  {
    assert!(
      GameDebugView::ALL.contains(&view),
      "{view:?} is not listed, so no menu or line offers it"
    );
    assert_eq!(view.get_render(), render, "{view:?} draws another view");
    assert_eq!(
      serde_json::to_value(view).expect("a name"),
      view.get_name(),
      "`view debug` takes {view:?} by the name the game writes"
    );
  }

  assert_eq!(GameDebugView::ALL.len(), listed.len(), "the list holds nothing else");
  assert_eq!(
    listed
      .iter()
      .map(|view| view.get_name())
      .collect::<BTreeSet<&str>>()
      .len(),
    listed.len(),
    "no two share a name"
  );
}

#[test]
fn lists_every_kind_drawn_each_by_a_name_of_its_own() {
  // Matched with no wildcard, so a kind added fails this test's build until it is listed here.
  let every = |kind: GameDrawKind| match kind {
    GameDrawKind::Squads
    | GameDrawKind::Smarts
    | GameDrawKind::Switch
    | GameDrawKind::Graph
    | GameDrawKind::Volumes
    | GameDrawKind::Ladders
    | GameDrawKind::Paths
    | GameDrawKind::Falls => kind,
  };
  let kinds: [GameDrawKind; 8] = [
    GameDrawKind::Squads,
    GameDrawKind::Smarts,
    GameDrawKind::Switch,
    GameDrawKind::Graph,
    GameDrawKind::Volumes,
    GameDrawKind::Ladders,
    GameDrawKind::Paths,
    GameDrawKind::Falls,
  ]
  .map(every);

  assert_eq!(BTreeSet::from(kinds), BTreeSet::from(GameDrawKind::ALL));
  assert!(
    kinds
      .into_iter()
      .all(|kind| serde_json::to_value(kind).expect("a name") == kind.get_name()),
    "`draw` takes each kind by the name the game writes"
  );
}
