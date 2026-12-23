# xrf-game-ballistics

Flies bullets in the game loop the way X-Ray's single-player bullet manager does, and sets off blasts as its explosives
do, so a replay plays both the same.

## Shots

A `Shot` (from [xrf-game-contract](../xrf-game-contract/README.md)) is a round leaving a barrel: its aim, the dispersion
its pellets draw from, and each pellet's speed, power, impulse, range, piercing and chance to hit the player. Each
pellet leaves at an angle off the aim drawn roughly normally, with a third of the dispersion as its deviation and the
dispersion as its limit.

## Flight

`Bullet` and `BulletTrajectory` follow X-Ray's trajectory:

- Air resistance (`[bullet_manager]` `air_resistance_k`, not the round's own) lowers the starting velocity linearly
  until the bullet only falls.
- Each step traces the arc as straight segments that stray at most 0.1 m from it.
- A bullet stops when it is slower than 1 m/s, past its range, outside the level's bounds (open above), stuck, or after
  32 trajectory restarts in one step.

## Hits

`BulletHit` lists the level faces and body bone shapes a segment crosses, nearest first (a face before a shape at the
same distance). The game material of each (from `gamemtl.xr`) decides what happens:

- A material with no shoot factor lets the bullet pass.
- Otherwise the bullet may **ricochet**, at most once, by a draw weighted by how close its reflected direction stays to
  its path, unless the material or round forbids it.
- It **sticks** when its piercing is below the material's.
- Otherwise it **pierces**, keeping the share of its piercing left, its direction bent by up to two degrees.

A bullet that enters a face from the front loses speed by the material's density until it meets another face; bodies do
not slow it. The trajectory restarts where it met the surface. A hit strikes with power scaled by the speed kept and an
impulse from the speed lost.

## Bodies

The caller passes the bodies a bullet can hit as `BulletTargets` (`()` for none). Each hit names the object, the bone,
the distance, the bone's material and the shape's centre. The shooter's own body is ignored for the first 3 m of flight
(`parent_ignore_distance`).

The caller also passes the living player, because X-Ray lets another creature's bullet miss the actor. The chance to
hit falls linearly from 1 at the muzzle to the weapon's `hit_probability_gd_novice` after `[bullet_manager]`
`hit_probability_max_dist` metres of flight (3 m by default). It is drawn where a traced line first meets one of the
player's shapes. A bullet that misses flies on as if the player were not there.

Random draws come from one stream per tick, keyed by the game seed.

## Blasts

`Blasts::step` sets off every `Blast` waiting in the game's state, each the wave of an exploding section at a place
(`CExplosive`). `BlastConfigs` reads every section with a `blast_r` above 0: grenades, rockets, barrels, gas tanks.

- A blast reaches every `BlastTarget` within its radius at once. Its power and impulse are three times weaker at the
  radius than at the centre.
- It is traced to five fixed points on a body. X-Ray draws them at random; fixed ones need no random stream and give a
  body half behind a wall half the blast.
- Each level face between takes the share its material's shoot factor names, as it does of a bullet, so a bush shelters
  no one and stone does. Bodies and obstacles shelter nothing.
- A body is thrown away from the blast and up by `up_throw_factor`, at twice the section's `blast_impulse`. Of the
  living, X-Ray's impulses move its actor alone, and by them a grenade would knock down only those it kills. The power
  is as configured.

A blast is the wave alone: fragments, light, particles and sound are not built.

## Checks

Run `cargo test --locked -p xrf-game-ballistics` from the repository root.
