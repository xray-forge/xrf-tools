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
- **`CreatureShapes`** reads each section's first box (`ph_box0_center`, `ph_box0_size`) and turns it into a capsule:
  the radius is half the narrower width, the height is the box's. It reads the mass (`ph_mass`) too. A stalker is 0.7 m
  across and 1.8 m tall. It also reads what a blast must do to knock the creature down. A launched creature falls as a
  character of the same `CreatureShape`, which passes through its own obstacle.

## Limits

Obstacles are solid and still: nothing pushes them, and the player slides along them. Their bodies sleep, so standing
ones cost the physics step nothing. Bullets and sight tests pass through them, since level rays only meet level faces.
A boned prop stands in its bind pose.

The crate depends on the object registry, the physics world, configs and the visual readers, never on another system.

## Checks

Run `cargo test --locked -p xrf-game-collision` from the repository root.
