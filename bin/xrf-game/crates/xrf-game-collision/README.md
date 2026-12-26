# xrf-game-collision

Makes online props and living creatures solid obstacles in the level's physics, so the player stops at boxes, items and
stalkers. Obstacles are rebuilt from the object registry before anything moves each step, so a loaded game collides as
the saved one did, even though saves hold no physics bodies.

## What stands as an obstacle

| Object                                                             | Obstacle                                                   |
| ------------------------------------------------------------------ | ---------------------------------------------------------- |
| Living creature                                                    | A kinematic capsule where its record stands.               |
| Item, inventory box, or physics-shell object that nothing holds    | A static body in its visual's shell, turned by its angles. |
| The player, the dead, those off their feet, and held items         | Nothing.                                                   |
| Zones and restrictors                                              | Nothing.                                                   |
| An object whose visual gives no shell, or an item made during play | Nothing.                                                   |

Physics-shell objects are the classes that hold one in X-Ray: physics, breakable and skeleton objects, lamps, cars,
helicopters, mounted guns and search lights. Inventory boxes also stand as obstacles, although X-Ray gives them none.

## Parts

- **`Obstacles`** keeps one entry per obstacle, in id order. `sync` runs before movement each step: it adds missing
  bodies, rebuilds those whose shape changed, moves those that moved, and removes those gone offline, held or dead. An
  unchanged object costs a few lookups and no allocation.
- **`ShellCache`** reads each visual's shell once and keeps the shape, or why there is none (logged once). It reads
  ahead for props about to come online and prefetches all online props when a game opens. It is static data and never
  saved.
- **`ShellParts`** builds a physics object's shell as X-Ray does: a boned visual's bone shapes in its bind pose
  (skipping bones without a shape or marked `sfNoPhysics`), else the box its header declares, never thinner than 1 cm.
- **`CreatureBodies`** makes a capsule of each `creature_body` definition, and **`CreatureShapes`** holds the one each
  creature's section names. A launched creature falls as a character of the same `CreatureShape`, which passes through
  its own obstacle.

## Creature bodies

A `creature_body` definition ([xrf-game-definition](../xrf-game-definition/README.md)) is the body the creatures naming
it stand in. Others walk through a creature that names none.

```ltx
[creature.dog_normal]
body = dog

[creature_body.dog]
height = 0.8
radius = 0.35
center_height = 0.2
mass = 40
```

- A body lower than it is wide is a failure.
- `center_height` is left out for a body that stands on its feet. X-Ray sinks some monsters into the ground.
- `knockdown_speed` is the least speed a blast must give it to knock it down, and `killing_impulse_factor` how much
  harder the hit that kills it moves it.

## Limits

Obstacles are solid and still: nothing pushes them, and the player slides along them. Their bodies sleep, so standing
ones cost the physics step nothing. Bullets and sight tests pass through them, since level rays only meet level faces.
A boned prop stands in its bind pose.

The crate depends on the object registry, the physics world, the definition loader and the visual readers, never on
another system.

## Checks

Run `cargo test --locked -p xrf-game-collision` from the repository root.
