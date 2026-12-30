# xrf-game-collision

Makes online props and living creatures solid obstacles in the level's physics, so the player stops at boxes, items and
stalkers. Obstacles are synced from the object registry before anything moves each step, so a loaded game collides as
the saved one did, although saves hold no physics bodies.

## What stands as an obstacle

| Object                                                             | Obstacle                                                   |
| ------------------------------------------------------------------ | ---------------------------------------------------------- |
| Living creature                                                    | A kinematic capsule where its record stands.               |
| Item or solid object that nothing holds                            | A static body in its visual's shell, turned by its angles. |
| The player, the dead, those off their feet, and held items         | Nothing.                                                   |
| Zones and restrictors                                              | Nothing.                                                   |
| An object whose visual gives no shell, or an item made during play | Nothing.                                                   |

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
marked `sfNoPhysics`, or else the box the visual's header declares, never thinner than 1 cm.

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

- Nothing pushes an obstacle, and the player slides along it. Obstacles sleep, so standing ones cost the physics step
  nothing.
- Bullets and sight tests pass through obstacles, because level rays only meet level faces.
- A boned prop stands in its bind pose.
- The crate depends on the object registry, the physics world, the definition loader and the visual readers, never on
  another system.

## Checks

Run `cargo test --locked -p xrf-game-collision` from the repository root.
