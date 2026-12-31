use std::f32::consts::FRAC_PI_2;

use xrf_game_objects::{ObjectId, ObjectPlace, TeleportCause};
use xrf_math::Aabb;
use xrf_math::glam::{Quat, Vec3};
use xrf_physics::{ObstaclePlace, ObstacleShape, PhysicsWorld, StillBody};

use crate::obstacle::obstacles::Obstacles;
use crate::rigid::rigid_bodies::RigidBodies;
use crate::rigid::rigid_bodies_context::RigidBodiesContext;
use crate::rigid::rigid_body::RigidBody;
use crate::rigid::rigid_body_toss::RigidBodyToss;

impl RigidBodies {
  /// Least speed in m/s of a body that sets an item at rest moving. A slower one only leans on it.
  const WAKE_SPEED: f32 = 0.5;

  /// Most metres an item is raised above where it is let go, to start clear of other items.
  const MOST_LIFT: f32 = 1.0;

  /// Metres between the heights tried up to [`Self::MOST_LIFT`].
  const LIFT_STEP: f32 = 0.1;

  /// Metres between the places of two items past which neither can lie on the other, so no shell is read.
  const MOST_APART: f32 = 3.0;

  /// Starts the fall of object `id`, dropped where its record stands, by `toss`.
  ///
  /// It starts clear of the level's faces and of solid props, and above any item in its way, as two that start inside
  /// each other stay caught. Against a wall or a prop it is pulled back to who dropped it, and turned if it must be. It
  /// is laid on the ground at once when it has no room at all, when its visual gives no shell, or without a level.
  pub fn drop(context: &mut RigidBodiesContext<'_>, id: ObjectId, toss: RigidBodyToss) {
    let Some(place) = context.objects.get_place(id) else {
      return;
    };
    let start: Option<ObjectPlace> = Self::find_shape(context, id)
      .filter(|_| context.physics.get_level_bounds().is_some())
      .and_then(|shape| Self::find_room(context, id, &shape, place, toss.origin));
    let Some(start) = start else {
      Self::lay_down(context, id, place, toss.origin);

      return;
    };

    if !start.is_same(&place) {
      context.objects.teleport_to(id, start, TeleportCause::Drop);
    }

    context.bodies.insert(
      id,
      RigidBody {
        velocity: toss.velocity,
        spin: toss.spin,
        ..RigidBody::of_rest(start, toss.origin)
      },
      context.time.tick,
    );
  }

  /// Ends the fall of object `id`, now held.
  pub fn hold(context: &mut RigidBodiesContext<'_>, id: ObjectId) {
    context.bodies.remove(id);
  }

  /// Starts the falls of the items at rest that a body moving fast enough meets in the next `seconds`, and of those
  /// that touch them.
  pub(crate) fn wake_hit(context: &mut RigidBodiesContext<'_>, seconds: f32) {
    let fast: Vec<(ObjectId, RigidBody)> = context
      .bodies
      .iter()
      .filter(|(id, body)| context.objects.is_online(*id) && body.velocity.length() > Self::WAKE_SPEED)
      .map(|(id, body)| (id, *body))
      .collect();
    let mut centers: Vec<Vec3> = Vec::with_capacity(fast.len());
    let mut paths: Vec<Aabb> = Vec::with_capacity(fast.len());

    for (id, body) in fast {
      let (Some(place), Some(shape)) = (context.objects.get_place(id), Self::find_shape(context, id)) else {
        continue;
      };
      let bounds_at = |position: Vec3| {
        shape.find_bounds(ObstaclePlace {
          position,
          rotation: body.rotation,
        })
      };

      centers.push(place.position);
      paths.push(bounds_at(place.position).merge(&bounds_at(place.position + body.velocity * seconds)));
    }

    if paths.is_empty() {
      return;
    }

    let hit: Vec<ObjectId> = context
      .obstacles
      .list_props_near(&centers, Self::REACH)
      .into_iter()
      .filter(|(id, still)| {
        let is_loose: bool =
          context.objects.get_items().contains(*id) && !context.bodies.contains(*id) && !(context.is_moved)(*id);

        is_loose && {
          let bounds: Aabb = still.shape.find_bounds(still.place);

          paths.iter().any(|path| Self::is_touching(path, &bounds))
        }
      })
      .map(|(id, _)| id)
      .collect();

    for id in hit {
      Self::wake(context, id);
      Self::wake_touching(context, id);
    }
  }

  /// Starts the fall of object `id` where it lies, unless it falls already.
  fn wake(context: &mut RigidBodiesContext<'_>, id: ObjectId) {
    if let Some(place) = context.objects.get_place(id)
      && !context.bodies.contains(id)
    {
      context
        .bodies
        .insert(id, RigidBody::of_rest(place, place.position), context.time.tick);
    }
  }

  /// Starts the falls of the items at rest that touch `id`, and of those that touch them, when it is taken or starts to
  /// move. It is found where its record last stood.
  ///
  /// Any of them may lean on it, whichever is higher. One that did not rests again where it is.
  pub fn wake_touching(context: &mut RigidBodiesContext<'_>, id: ObjectId) {
    let mut stands: Vec<(ObjectPlace, Aabb)> = Self::find_stand(context, id).into_iter().collect();

    while let Some((place, bounds)) = stands.pop() {
      for id in Self::list_loose_near(context, place.position) {
        if context.bodies.contains(id) {
          continue;
        }

        if let Some(stand) = Self::find_stand(context, id).filter(|(_, other)| Self::is_touching(other, &bounds)) {
          Self::wake(context, id);
          stands.push(stand);
        }
      }
    }
  }

  /// Returns the online items near `position` that nothing holds, at rest or falling, in id order.
  fn list_loose_near(context: &RigidBodiesContext<'_>, position: Vec3) -> Vec<ObjectId> {
    context
      .objects
      .get_online()
      .iter()
      .map(|(id, _)| id)
      .filter(|id| {
        context.objects.get_items().contains(*id)
          && context.objects.get_parent(*id).is_none()
          && !(context.is_moved)(*id)
          && context
            .objects
            .get_place(*id)
            .is_some_and(|place| place.position.distance(position) < Self::MOST_APART)
      })
      .collect()
  }

  /// Returns the shells of the online solid props, no items, that reach within [`Self::REACH`] metres of `position`, in
  /// id order. They are read from the records, as the obstacles stand only from the first sync after a load.
  fn list_solid_props_near(
    context: &mut RigidBodiesContext<'_>,
    position: Vec3,
  ) -> Vec<(ObstacleShape, ObstaclePlace)> {
    let props: Vec<(ObjectId, ObjectPlace)> = context
      .objects
      .get_online()
      .iter()
      .map(|(id, _)| id)
      .filter(|id| {
        !context.objects.get_items().contains(*id)
          && Obstacles::find_prop_visual(*id, context.objects, context.solids).is_some()
      })
      .filter_map(|id| Some((id, context.objects.get_place(id)?)))
      .collect();

    props
      .into_iter()
      .filter_map(|(id, place)| {
        let shape: ObstacleShape = Self::find_shape(context, id)?;
        let near: f32 = Self::REACH + shape.get_reach();

        (place.position.distance_squared(position) <= near * near).then(|| {
          (
            shape,
            ObstaclePlace {
              position: place.position,
              rotation: ObjectPlace::get_rotation(place.direction),
            },
          )
        })
      })
      .collect()
  }

  /// Returns the place of object `id` and the box around it; `None` for one without a shell.
  fn find_stand(context: &mut RigidBodiesContext<'_>, id: ObjectId) -> Option<(ObjectPlace, Aabb)> {
    let place: ObjectPlace = context.objects.get_place(id)?;
    let shape: ObstacleShape = Self::find_shape(context, id)?;

    Some((
      place,
      shape.find_bounds(ObstaclePlace {
        position: place.position,
        rotation: ObjectPlace::get_rotation(place.direction),
      }),
    ))
  }

  /// Returns the first place where object `id` of `shape` touches no face of the level, no solid prop and no other
  /// item: at `place`, over `origin`, there turned across, and there on end, each raised by up to [`Self::MOST_LIFT`]
  /// to clear the items.
  ///
  /// With none, one inside an item will do, then one inside a prop, but never one in the level.
  fn find_room(
    context: &mut RigidBodiesContext<'_>,
    id: ObjectId,
    shape: &ObstacleShape,
    place: ObjectPlace,
    origin: Vec3,
  ) -> Option<ObjectPlace> {
    let physics: &PhysicsWorld = context.physics;
    let props: Vec<(ObstacleShape, ObstaclePlace)> = Self::list_solid_props_near(context, place.position);
    let props: Vec<StillBody<'_>> = props
      .iter()
      .map(|(shape, place)| StillBody { shape, place: *place })
      .collect();
    let others: Vec<Aabb> = Self::list_loose_near(context, place.position)
      .into_iter()
      .filter(|other| *other != id)
      .filter_map(|other| Self::find_stand(context, other))
      .map(|(_, bounds)| bounds)
      .collect();
    let over: ObjectPlace = ObjectPlace {
      position: origin.with_y(place.position.y),
      ..place
    };
    let (center, half_extents): (Vec3, Vec3) = shape.get_box();
    let is_in_level = |place: &ObjectPlace| {
      let rotation: Quat = ObjectPlace::get_rotation(place.direction);

      !matches!(
        physics.is_box_in_solid(place.position + rotation * center, rotation, half_extents),
        Ok(false)
      )
    };
    let is_in_prop = |place: &ObjectPlace| {
      let rotation: Quat = ObjectPlace::get_rotation(place.direction);

      !matches!(
        PhysicsWorld::is_box_in_bodies(place.position + rotation * center, rotation, half_extents, &props),
        Ok(false)
      )
    };
    let is_apart = |place: &ObjectPlace| {
      let bounds: Aabb = shape.find_bounds(ObstaclePlace {
        position: place.position,
        rotation: ObjectPlace::get_rotation(place.direction),
      });

      !others.iter().any(|other| Self::is_touching(&bounds, other))
    };
    let places: Vec<ObjectPlace> = [
      place,
      over,
      ObjectPlace {
        direction: over.direction + Vec3::Y * FRAC_PI_2,
        ..over
      },
      ObjectPlace {
        direction: over.direction.with_x(FRAC_PI_2),
        ..over
      },
    ]
    .into_iter()
    .filter(|place| !is_in_level(place))
    .collect();
    let clear: Vec<ObjectPlace> = places.iter().copied().filter(|place| !is_in_prop(place)).collect();
    let raised: Option<ObjectPlace> = clear.iter().find_map(|start| {
      // No higher than the ceiling, past which there may be another room.
      let height: f32 = physics
        .cast_solid_ray(start.position, Vec3::Y * Self::MOST_LIFT)
        .ok()
        .flatten()
        .unwrap_or(Self::MOST_LIFT);

      (0..=(height / Self::LIFT_STEP) as u32)
        .map(|step| ObjectPlace {
          position: start.position + Vec3::Y * (step as f32 * Self::LIFT_STEP),
          ..*start
        })
        .find(|place| is_apart(place) && !is_in_level(place) && !is_in_prop(place))
    });

    raised.or(clear.first().copied()).or(places.first().copied())
  }
}
