# xrf-game-collision

Makes online props and living creatures solid obstacles in the level's physics, so the player stops at boxes, items and
stalkers, and lets dropped items fall. Obstacles are synced from the object registry before anything moves each step, so
a loaded game collides as the saved one did, although saves hold no physics bodies.

## What stands as an obstacle

| Object                                                             | Obstacle                                                   |
| ------------------------------------------------------------------ | ---------------------------------------------------------- |
| Living creature                                                    | A kinematic capsule where its record stands.               |
| Item or solid object that nothing holds                            | A static body in its visual's shell, turned by its angles. |
| The player, the dead, those off their feet, and held items         | Nothing.                                                   |
| Items that fall and projectiles in flight                          | Nothing.                                                   |
| Zones and restrictors                                              | Nothing.                                                   |
| An object whose visual gives no shell                              | Nothing.                                                   |

A solid object is one whose entity is in `ObstaclesContext::solids`, which the caller fills from the `is_solid` of the
entity definitions. The X-Ray import sets it for the classes that hold a physics shell there: physics, breakable and
skeleton objects, lamps, cars, helicopters, mounted guns and search lights. Inventory boxes get it too, although X-Ray
gives them no shell.

## Usage

- Call `Obstacles::sync` before movement each step. It adds, rebuilds, moves and removes bodies in id order to match the
  registry.
- Call `Obstacles::prefetch` when a game opens and `ShellCache::read_ahead` for props about to come online, so no step
  waits for a shell to be read.
- Call `Obstacles::release` before a load replaces the registry.
- `Obstacles::find_character` returns the character a launched creature falls as. It passes through its own obstacle.

`ShellParts` builds a prop's shell as X-Ray does: the bone shapes of a boned visual in its bind pose, without bones
that ignore physics, or else the visual's bounding box, never thinner than 1 cm.

## Falling items

A dropped item falls as a rigid body in its visual's shell: it bounces, tips over and comes to rest on the level, on
props or on other items. `RigidBodies` moves it, and `RigidBody` is its motion, saved with the game.

- `RigidBodies::drop` starts a fall with the speed and spin of its `RigidBodyToss`. An item that would start in a wall
  or a solid prop is pulled back to who dropped it, and turned if it must be. One that would start inside another item
  starts above it. One without room or without a shell is laid on the ground at once.
- `RigidBodies::step` moves everything that falls, after `Obstacles::sync`. Falling items push each other apart, and
  one that hits an item at rest sets it and what touches it moving. Props do not move. Creatures are passed through, so
  nothing sticks to who dropped it.
- An item is still once it has stayed within 1.5 cm for half a second, or has spent 5 s on the ground. It rests when it
  and all that touch it are still. It then loses its `RigidBody` and stands as an obstacle where it lies.
- `RigidBodies::wake_touching` lets a pile fall when an item of it is taken.
- An item that falls out of the level is put back where its owner stood, and a warning tells where that happened.
- An item keeps falling only while online. It goes on once it is back.

## Creature bodies

A `creature_body` definition ([xrf-game-definition](../xrf-game-definition/README.md)) is the body of the creatures
naming it. A creature that names none is no obstacle.

```ltx
[creature.dog_normal]
type = monster
body = dog

[creature_body.dog]
height = 0.8
radius = 0.35
center_height = 0.2
mass = 40
crash_damage_type = impact
```

- A body lower than it is wide is a failure.
- Leave out `center_height` for a body that stands on its feet. X-Ray sinks some monsters into the ground.
- `knockdown_speed` is the least speed a blast must give the body to knock it down, 0.8 m/s by default.
- `killing_impulse_factor` multiplies the impulse of the hit that kills the creature, 6 by default.
- `crash_damage_type` is the damage type of a landing too hard for the body. Without it, no landing hurts the creature.
- `injurious_crash_damage_type` is the type on ground that hurts by itself, such as burning ground. By default it is
  that of any other landing.

## Limits

- Only a falling item moves an obstacle, and only another item. A blast does not, and the player slides along it.
- Obstacles sleep, so standing ones cost the physics step nothing.
- Bullets and sight tests pass through obstacles, because level rays only meet level faces.
- A boned prop stands in its bind pose.
- The crate depends on the object registry, the physics world, the definition loader and the visual readers, never on
  another system.

## Checks

Run `cargo test --locked -p xrf-game-collision` from the repository root.
