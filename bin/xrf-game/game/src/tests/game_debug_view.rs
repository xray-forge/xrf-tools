use std::collections::BTreeSet;

use xrf_renderer::RenderDebugView;

use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;

/// Every view the renderer draws, as its type lists them; `game_view` below matches each with no wildcard, so a view
/// the renderer adds fails this test's build until it is listed here and given a game view or none.
const RENDER_VIEWS: [RenderDebugView; 35] = [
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
  RenderDebugView::Motion,
  RenderDebugView::IndirectLight,
  RenderDebugView::Reflections,
  RenderDebugView::ReflectionEnds,
  RenderDebugView::Parallax,
  RenderDebugView::Bumps,
  RenderDebugView::Heights,
  RenderDebugView::Luminance,
  RenderDebugView::AlbedoRange,
  RenderDebugView::Overdraw,
  RenderDebugView::Cascades,
  RenderDebugView::LampsPerCluster,
  RenderDebugView::SampledMip,
  RenderDebugView::Specular,
  RenderDebugView::DetailSun,
  RenderDebugView::DetailHemi,
  RenderDebugView::DetailLight,
  RenderDebugView::AiHighCover,
  RenderDebugView::AiLowCover,
  RenderDebugView::AiLinks,
  RenderDebugView::FsrMasks,
  RenderDebugView::FsrHistoryTrust,
  RenderDebugView::FsrLocks,
  RenderDebugView::FsrLumaInstability,
  RenderDebugView::FsrFrameShare,
];

/// The game's view of the renderer's `view`, none for the upscaler's own, which the game does not offer.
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
    RenderDebugView::Motion => GameDebugView::Motion,
    RenderDebugView::IndirectLight => GameDebugView::IndirectLight,
    RenderDebugView::Reflections => GameDebugView::Reflections,
    RenderDebugView::ReflectionEnds => GameDebugView::ReflectionEnds,
    RenderDebugView::Parallax => GameDebugView::Parallax,
    RenderDebugView::Bumps => GameDebugView::Bumps,
    RenderDebugView::Heights => GameDebugView::Heights,
    RenderDebugView::Luminance => GameDebugView::Luminance,
    RenderDebugView::AlbedoRange => GameDebugView::AlbedoRange,
    RenderDebugView::Overdraw => GameDebugView::Overdraw,
    RenderDebugView::Cascades => GameDebugView::Cascades,
    RenderDebugView::LampsPerCluster => GameDebugView::LampsPerCluster,
    RenderDebugView::SampledMip => GameDebugView::SampledMip,
    RenderDebugView::Specular => GameDebugView::Specular,
    RenderDebugView::DetailSun => GameDebugView::DetailSun,
    RenderDebugView::DetailHemi => GameDebugView::DetailHemi,
    RenderDebugView::DetailLight => GameDebugView::DetailLight,
    RenderDebugView::AiHighCover => GameDebugView::AiHighCover,
    RenderDebugView::AiLowCover => GameDebugView::AiLowCover,
    RenderDebugView::AiLinks => GameDebugView::AiLinks,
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
    assert_eq!(GameDebugView::of_name(view.get_name()), Some(view));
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
    | GameDrawKind::Volumes => kind,
  };
  let kinds: [GameDrawKind; 5] = [
    GameDrawKind::Squads,
    GameDrawKind::Smarts,
    GameDrawKind::Switch,
    GameDrawKind::Graph,
    GameDrawKind::Volumes,
  ]
  .map(every);

  assert_eq!(BTreeSet::from(kinds), BTreeSet::from(GameDrawKind::ALL));
  assert!(
    kinds
      .into_iter()
      .all(|kind| GameDrawKind::of_name(kind.get_name()) == Some(kind))
  );
}
