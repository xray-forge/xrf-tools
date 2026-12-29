use xrf_renderer_core::GraphDeclaration;

use crate::feature::scene::drawable::draw::drawable_kind_readied::DrawableKindReadied;
use crate::feature::scene::drawable::drawable_kind_traced::DrawableKindTraced;
use crate::feature::scene::drawable::drawable_trace_instance::DrawableTraceInstance;
use crate::feature::scene::drawable::movable::movable_view::MovableView;
use crate::feature::scene::grass::cards::grass_card_handles::GrassCardHandles;
use crate::feature::scene::grass::grass_view::GrassView;
use crate::feature::scene::grass::level::grass_source::GrassSource;
use crate::feature::scene::grass::trace::grass_trace_source::GrassTraceSource;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::view_record::ViewRecord;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;

/// Drawable kind beside the static scene as a view finds it each frame, before it is readied. The scene group draws it
/// and the view's TLAS takes its instances from here.
#[derive(Clone, Copy)]
pub(crate) enum DrawableKindSource<'a> {
  /// View's grass over the level's.
  Grass {
    view: &'a GrassView,
    source: GrassSource<'a>,
  },
  /// View's casting of the movable objects, with the scene trace whose structures and instance table their traced
  /// instances use.
  Movable {
    view: &'a MovableView,
    statics: &'a StaticScene,
    trace: Option<&'a StaticTrace>,
  },
}

impl<'a> DrawableKindSource<'a> {
  /// Lists every drawable kind beside the static scene that a view draws and traces this frame.
  pub(crate) fn list(
    grass: &'a GrassView,
    movable: &'a MovableView,
    scene: &'a LevelScene,
    passes: LevelPasses<'a>,
  ) -> [Self; 2] {
    [
      Self::Grass {
        view: grass,
        source: GrassSource {
          pass: &passes.scene.grass,
          level: scene.grass.get_level(),
        },
      },
      Self::Movable {
        view: movable,
        statics: &scene.statics,
        trace: scene.trace.as_ref(),
      },
    ]
  }

  /// Readies the kind before the static depth pass, as grass plants stale ring cells. Returns `None` when it draws
  /// nothing.
  pub(crate) fn add_ready(self, declaration: GraphDeclaration<'_, 'a>) -> Option<DrawableKindReadied<'a>> {
    match self {
      Self::Grass { view, source } => {
        view
          .add_planting(declaration, source)
          .map(|planting| DrawableKindReadied::Grass {
            view,
            source,
            planting,
            cards: None,
          })
      }
      Self::Movable { view, .. } => view.is_casting().then_some(DrawableKindReadied::Movable { view }),
    }
  }

  /// Appends the kind's instances to the view's top level: the grass cards, or each movable object at its position.
  pub(crate) fn list_trace_instances(&self, instances: &mut Vec<DrawableTraceInstance<'a>>) {
    match *self {
      Self::Grass { view, .. } => instances.extend(view.get_trace_instance()),
      Self::Movable { statics, trace, .. } => {
        if let Some(trace) = trace {
          instances.extend(trace.list_movable_instances(statics));
        }
      }
    }
  }

  /// Records the kind's TLAS bindings from `readied`, binding `empty` where it has none. Returns `None` for a kind
  /// without bindings of its own, such as movable objects.
  pub(crate) fn add_trace(
    &self,
    declaration: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    readied: &[DrawableKindReadied<'a>],
    empty: &'a wgpu::Buffer,
  ) -> Option<DrawableKindTraced> {
    match *self {
      Self::Grass { view, source } => {
        let cards: Option<GrassCardHandles> = readied.iter().find_map(|kind| match kind {
          DrawableKindReadied::Grass { cards, .. } => *cards,
          DrawableKindReadied::Movable { .. } => None,
        });

        Some(DrawableKindTraced::Grass(view.add_trace(
          declaration,
          record,
          GrassTraceSource {
            level: source.level,
            cards,
            empty,
          },
        )))
      }
      Self::Movable { .. } => None,
    }
  }
}
