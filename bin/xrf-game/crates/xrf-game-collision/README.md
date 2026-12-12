# xrf-game-collision

What the player collides with besides the level: online props and living creatures stood as obstacles in the level's
physics, made what the object registry says on every step before anything moves, so a loaded game collides as the
saved one did although no save holds a body.

- **`Obstacles`** keeps an `ObstacleEntry` per object standing as an obstacle, in id order: its `ObstacleForm`, the
  record's position and a prop's angles its body was placed at, and its body. `sync` (an act system before movement)
  makes those missing, makes again those changed in form, places again those that moved and sweeps those gone offline,
  taken or dead; an object standing as it did costs a few lookups and no allocation. A visual whose shell gives none
  keeps an entry without a body, so its shell is not asked for again until the object changes. A living creature with a
  form stands as a `Kinematic` capsule where its record stands; an item, or an object of a class that holds a physics
  shell in X-Ray (`CPhysicsShellHolder`: physics, breakable and skeleton objects, lamps, cars, helicopters, mounted
  guns, search lights), held by none, stands `Static` in its visual's shell where its record puts it, turned by its
  spawn angles. Inventory boxes stand too, although X-Ray gives them no shell. The player, the dead, held items, zones,
  restrictors and objects whose visual gives no shell stand as nothing. `prefetch` reads the shells of every online
  prop's visual as a game opens.
- **`ShellCache`** reads a visual's shell through a `ShellSource` once (`xrf-job`'s `ReadAhead`) and keeps the
  `ObstacleShape`, or why it gave none (said once at warning level), for the game: `prefetch` as a game opens,
  `read_ahead` on the game's pool for props soon online, else at once when a prop first stands in it. The game keeps it
  with its other static data, never digested.
- **`ShellParts`** is X-Ray's shell rule for a physics object: a boned visual's bone shapes stood in its bind pose
  (`build_FromKinematics`), leaving out bones without a shape or marked `sfNoPhysics`, else the box its header declares
  (`P_build_SimpleShell`), never flatter than a 1 cm sheet.
- **`CreatureShapes`** reads each section's first box (`ph_box0_center`, `ph_box0_size`) as `CPHMovementControl` does
  and stands it as `CPHSimpleCharacter`'s capsule: its radius the narrower half width, its height the box's. A
  stalker is 0.7 m across and 1.8 m tall.

Obstacles are solid and still: nothing pushes a prop or a creature, and the player slides along them. Bullets and the
sight test pass through them, as level rays meet level faces alone. The bind pose stands for a boned prop's idle pose.
An item made in play has no visual, so it stands as nothing.

The crate depends on the object registry, the physics world, configs and the visual readers (`xrf-skeleton`,
`xrf-visual`'s `AnimatedSkeleton`), never on another system.

## Checks

Run `cargo test --locked -p xrf-game-collision` from the repository root.
