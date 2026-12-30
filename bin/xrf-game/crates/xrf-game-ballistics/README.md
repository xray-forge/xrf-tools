# xrf-game-ballistics

Flies bullets in the game loop as X-Ray's single-player bullet manager does, and sets off blasts as its explosives do.
`Ballistics::step` flies the bullets and `Blasts::step` sets off the blasts. A replay plays both the same.

## Shots

A `Shot` ([xrf-game-contract](../xrf-game-contract/README.md)) is a round leaving a barrel: its aim, its dispersion, and
the speed, power, impulse, range, piercing and chance to hit the player of each pellet. Each pellet leaves at a roughly
normal angle off the aim, with a third of the dispersion as its deviation and the dispersion as its limit.

## Flight

`Bullet` and `BulletTrajectory` follow X-Ray's trajectory:

- Air resistance (`[bullet_manager]` `air_resistance_k`, not the round's own) lowers the starting velocity linearly
  until the bullet only falls.
- Each step traces the arc as straight segments that stray at most 0.1 m from it.
- A bullet is removed when it is slower than 1 m/s, past its range, outside the level's bounds (open above), stuck, or
  after 32 trajectory restarts in one step.

## Hits

`BulletHit` records a level face or a body's bone shape a bullet meets. Contacts are taken nearest first, and a face
before a shape at the same distance. The surface's game material (from `gamemtl.xr`) decides the outcome:

- A material without a shoot factor lets the bullet pass.
- Otherwise the bullet may **ricochet**, at most once, by a draw against how close its reflected direction stays to its
  path, unless the material or round forbids it.
- It **sticks** when its piercing is below the material's.
- Otherwise it **pierces**, keeping the share of its piercing left, its direction bent by up to two degrees.

A bullet that enters a face from the front loses speed by the material's density until it meets another face. Bodies
have no density. The trajectory restarts at the surface. A hit has power scaled by the speed left and impulse scaled by
the speed lost.

## Bodies

The caller passes the bodies a bullet can hit as `BulletTargets` (`()` for none). The shooter's own body is ignored for
the first 3 m of flight (`parent_ignore_distance`).

The caller also passes the living player, because X-Ray lets another creature's bullet miss the actor. The chance to hit
falls linearly from 1 at the muzzle to the weapon's `hit_probability_gd_novice` after `[bullet_manager]`
`hit_probability_max_dist` metres of flight (3 m by default). It is drawn where a traced line first meets one of the
player's shapes. A bullet that misses flies on as if the player were not there.

Each shot's dispersion and each bullet's impacts in a tick draw from their own random stream of the game.

## Blasts

A `Blast` is the wave of an exploding entity at a place (`CExplosive`). A `blast` definition
([xrf-game-definition](../xrf-game-definition/README.md)) describes it, and each entity that explodes names one:
grenades, barrels, gas tanks. `BlastDefinitions` holds them by entity.

```ltx
[entity.grenade_f1]
blast = grenade_f1

[blast.grenade_f1]
radius = 6
power = 3
impulse = 150
up_throw = 1.2
damage_type = explosion
```

`damage_type` is required, and a type that the game does not declare fails the load.

- A blast reaches every `BlastTarget` within its radius at once. Its power and impulse are three times weaker at the
  radius than at the centre.
- It is traced to five fixed points on a body, so a body half behind a wall takes half the blast. X-Ray draws the points
  at random.
- Each level face on the way takes a share by its material's shoot factor, as it does of a bullet: a bush shelters no
  one and stone does. Bodies and obstacles shelter nothing.
- A body is thrown away from the blast and up by `up_throw`, at twice the definition's `impulse`. At X-Ray's impulse,
  which moves only the actor among the living, a grenade would knock down only those it kills. The power is as
  configured.

Fragments, light, particles and sound are not built.

## Checks

Run `cargo test --locked -p xrf-game-ballistics` from the repository root.
