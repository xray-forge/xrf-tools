use xrf_renderer_core::GraphDeclaration;

use crate::feature::scene::drawable::draw::drawable_kind_readied::DrawableKindReadied;
use crate::feature::scene::drawable::drawable_kind_traced::DrawableKindTraced;
use crate::feature::scene::drawable::drawable_trace_instance::DrawableTraceInstance;
use crate::feature::scene::drawable::movable::movable_view::MovableView;
use crate::feature::scene::grass::cards::grass_card_handles::GrassCardHandles;
use crate::feature::scene::grass::grass_view::GrassView;
use crate::feature::scene::grass::level::grass_source::GrassSource;
use crate::feature::scene::grass::trace::grass_trace_source::GrassTraceSource;
use crate::pass::level_passes::LevelPasses;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::view::record::view_record::ViewRecord;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace::StaticTrace;

/// A drawable kind beside the static scene as a view finds it every frame, before the frame readies it, a variant a
/// kind: what the scene group draws each kind into the G-buffer through, and what the view's trace takes of it.
#[derive(Clone, Copy)]
pub(crate) enum DrawableKindSource<'a> {
  /// The view's grass over the level's.
  Grass {
    view: &'a GrassView,
    source: GrassSource<'a>,
  },
  /// The view's casting of the static scene's movable objects, and the scene's trace, whose structures and instance
  /// table their traced instances use.
  Movable {
    view: &'a MovableView,
    statics: &'a StaticScene,
    trace: Option<&'a StaticTrace>,
  },
}

impl<'a> DrawableKindSource<'a> {
  /// Every drawable kind beside the static scene a view draws and traces, as it finds them every frame from each kind's
  /// view of it and the `scene`'s level.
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

  /// Readies the kind's frame ahead of the static scene's depth, as the grass plants its ring's stale cells; none where
  /// it draws nothing this frame. The movable objects draw into the G-buffer with the static scene, so they ready
  /// nothing, standing only while they cast.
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

  /// Appends the kind's instances in the view's own top level, where the view traces it this frame: the grass's cards,
  /// or each movable object where it stands.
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

  /// Records the kind's part of the view's scene trace, which the trace binds whether or not the kind readied a frame:
  /// from what the frame `readied` of it, `empty` bound in place of what it holds none of; none for a kind the trace
  /// binds nothing of, as the movable objects, which are the scene's own geometry.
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
