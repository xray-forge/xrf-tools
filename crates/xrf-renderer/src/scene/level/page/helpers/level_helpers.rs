use std::f32::consts::TAU;

use xrf_collections::HashMap;
use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{RenderHelperObject, RenderHelperShape, RenderLevelHelpers, RenderMotionPose};

use crate::scene::level::page::helpers::level_helper_icon::LevelHelperIcon;
use crate::scene::level::page::helpers::level_helper_motion::LevelHelperMotion;
use crate::scene::level::page::helpers::level_helper_object::LevelHelperObject;
use crate::scene::static_scene::item::object::static_object_box::StaticObjectBox;

/// Wires and icons of the level's helpers in renderer space, shared by every view.
///
/// Built once per helper set, and moved when object motions move their objects.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct LevelHelpers {
  /// Number of the helper set, so a view rebuilds its wires when it changes.
  pub version: u64,
  /// Counter raised each frame a motion moved an object, so views rebuild their wires.
  pub moved: u64,
  /// Sorted by id, ascending.
  pub objects: Vec<LevelHelperObject>,
  /// Both ends of every wire.
  pub segments: Vec<[Vec3; 2]>,
  /// Position and picture of every icon.
  pub icons: Vec<LevelHelperIcon>,
  /// Objects moved by motions.
  carried: Vec<LevelHelperMotion>,
}

impl LevelHelpers {
  /// Segments in each great circle of a sphere.
  const CIRCLE_SEGMENTS: usize = 32;

  /// Builds the wires and icons of `helpers`; the scene that takes them numbers them.
  pub(crate) fn new(helpers: RenderLevelHelpers) -> Self {
    let mut segments: Vec<[Vec3; 2]> = Vec::new();
    let mut icons: Vec<LevelHelperIcon> = Vec::new();
    let mut built: Vec<(LevelHelperObject, Option<LevelHelperMotion>)> = helpers
      .objects
      .into_iter()
      .map(|object: RenderHelperObject| {
        let transform: Mat4 = Mat4::from_cols_array(&object.transform);
        let start: usize = segments.len();
        let first_icon: usize = icons.len();

        Self::stand(transform, &object.shapes, &mut segments, &mut icons);

        let place: Vec3 = transform.transform_point3(Vec3::ZERO);
        let helped: LevelHelperObject = LevelHelperObject {
          id: object.id,
          kind: object.kind,
          color: object.color,
          draw_distance: object.draw_distance,
          place,
          segments: start..segments.len(),
          icons: first_icon..icons.len(),
          model: object.shapes.iter().find_map(|shape| match shape {
            RenderHelperShape::Model { object } => Some(*object),
            _ => None,
          }),
          is_carried: object.motion.is_some(),
        };
        let carried: Option<LevelHelperMotion> = object.motion.map(|motion| LevelHelperMotion {
          object: 0,
          motion,
          axes: Mat4 {
            w_axis: Vec4::W,
            ..transform
          },
          shapes: object.shapes,
          place,
        });

        (helped, carried)
      })
      .collect();

    // Objects may share an id, such as a campfire's two sounds, so carried ones are found by index after the sort.
    built.sort_by_key(|(object, _)| object.id);

    let mut carried: Vec<LevelHelperMotion> = Vec::new();
    let objects: Vec<LevelHelperObject> = built
      .into_iter()
      .enumerate()
      .map(|(index, (object, motion))| {
        carried.extend(motion.map(|motion| LevelHelperMotion {
          object: index,
          ..motion
        }));
        object
      })
      .collect();

    Self {
      version: 0,
      moved: 0,
      objects,
      segments,
      icons,
      carried,
    }
  }

  /// Returns the helped object with `id`, if the scene has it.
  pub(crate) fn find(&self, id: u32) -> Option<&LevelHelperObject> {
    self
      .objects
      .binary_search_by_key(&id, |object| object.id)
      .ok()
      .map(|index| &self.objects[index])
  }

  /// Moves each carried object to its motion's position this frame, keeping its axes, and raises `moved` if any moved.
  /// An object whose motion is still loading stays.
  pub(crate) fn follow(&mut self, motions: &HashMap<String, RenderMotionPose>) {
    let Self {
      moved,
      objects,
      segments,
      icons,
      carried,
      ..
    } = self;
    let mut is_moved: bool = false;
    let mut wires: Vec<[Vec3; 2]> = Vec::new();
    let mut points: Vec<LevelHelperIcon> = Vec::new();

    for carried in carried.iter_mut() {
      let Some(pose) = motions.get(&carried.motion) else {
        continue;
      };
      let at: Vec3 = pose.transform.w_axis.truncate();
      // Helpers are in renderer space, which mirrors the engine's z.
      let place: Vec3 = Vec3::new(at.x, at.y, -at.z);

      if place == carried.place {
        continue;
      }

      let object: &mut LevelHelperObject = &mut objects[carried.object];

      wires.clear();
      points.clear();
      Self::stand(
        Mat4::from_translation(place) * carried.axes,
        &carried.shapes,
        &mut wires,
        &mut points,
      );
      segments[object.segments.clone()].copy_from_slice(&wires);
      icons[object.icons.clone()].copy_from_slice(&points);
      object.place = place;
      carried.place = place;
      is_moved = true;
    }

    if is_moved {
      *moved += 1;
    }
  }

  /// Adds the wires and icons of `shapes` at `transform`.
  fn stand(
    transform: Mat4,
    shapes: &[RenderHelperShape],
    segments: &mut Vec<[Vec3; 2]>,
    icons: &mut Vec<LevelHelperIcon>,
  ) {
    for shape in shapes {
      match shape {
        RenderHelperShape::Icon { center, icon } => icons.push(LevelHelperIcon {
          center: transform.transform_point3(Vec3::from_array(*center)),
          icon: *icon,
        }),
        shape => Self::add_shape(segments, transform, shape),
      }
    }
  }

  /// Adds a shape's wires under `transform`: three great circles of a sphere, twelve edges of a box, or segments as
  /// given. A model or an icon adds none.
  fn add_shape(segments: &mut Vec<[Vec3; 2]>, transform: Mat4, shape: &RenderHelperShape) {
    match shape {
      RenderHelperShape::Sphere { center, radius } => {
        let center: Vec3 = Vec3::from_array(*center);
        let planes: [(Vec3, Vec3); 3] = [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)];

        for (u, v) in planes {
          let point = |step: usize| -> Vec3 {
            let angle: f32 = TAU * step as f32 / Self::CIRCLE_SEGMENTS as f32;

            transform.transform_point3(center + (u * angle.cos() + v * angle.sin()) * *radius)
          };

          segments.extend((0..Self::CIRCLE_SEGMENTS).map(|step| [point(step), point(step + 1)]));
        }
      }
      RenderHelperShape::Box {
        axes: [i, j, k],
        center,
      } => {
        let [i, j, k, center] = [i, j, k, center].map(|it| Vec3::from_array(*it));
        let corner = |index: usize| -> Vec3 {
          let [x, y, z] = [index & 1, (index >> 1) & 1, (index >> 2) & 1].map(|bit| bit as f32 - 0.5);

          transform.transform_point3(center + i * x + j * y + k * z)
        };

        segments.extend(
          StaticObjectBox::EDGES
            .iter()
            .map(|(from, to)| [corner(*from), corner(*to)]),
        );
      }
      // A model's box is drawn only while it is hovered or selected, and an icon is drawn as itself.
      RenderHelperShape::Model { .. } | RenderHelperShape::Icon { .. } => {}
      RenderHelperShape::Segments { ends } => {
        segments.extend(
          ends
            .iter()
            .map(|ends| ends.map(|end| transform.transform_point3(Vec3::from_array(end)))),
        );
      }
    }
  }
}
