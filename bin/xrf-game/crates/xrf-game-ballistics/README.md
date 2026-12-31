# xrf-game-ballistics

Flies bullets in the game loop as X-Ray's single-player bullet manager does, sets off explosions as its explosives do,
flies projectiles (thrown grenades, launched rounds and rockets) and finds whom a strike hits. `Projectiles::step` flies
the projectiles, `Explosions::step` sets off the explosions, those of projectiles that ended among them, then
`Ballistics::step` flies the bullets, fragments among them, and `Strikes::find_targets` serves the strikes that land. A
replay plays all four the same.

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
the first 3 m of a round's flight (`parent_ignore_distance`). A fragment ignores nobody.

The caller also passes the living player, because X-Ray lets another creature's bullet miss the actor. The chance to hit
falls linearly from 1 at the muzzle to the weapon's `hit_probability_gd_novice` after `[bullet_manager]`
`hit_probability_max_dist` metres of flight (3 m by default). It is drawn where a traced line first meets one of the
player's shapes. A bullet that misses flies on as if the player were not there.

Each shot's dispersion and each bullet's impacts in a tick draw from their own random stream of the game.

## Explosions

An `Explosion` is an entity going off at a place (`CExplosive`). An `explosion` definition
([xrf-game-definition](../xrf-game-definition/README.md)) describes it, and each entity that explodes names one:
grenades, barrels, gas tanks. `ExplosionDefinitions` holds them by entity.

```ltx
[entity.grenade_f1]
explosion = grenade_f1

[explosion.grenade_f1]
particles = explosions\explosion_01
sound = weapons.t_rgd5_explosion

[explosion.grenade_f1.light]
color = 1.9, 1.4, 0.5
range = 25
time = 0.85

[explosion.grenade_f1.blast]
radius = 6
power = 3
impulse = 150
up_throw = 1.2
damage_type = explosion

[explosion.grenade_f1.fragments]
count = 12
speed = 50
range = 20
power = 0.3
impulse = 100
armor_piercing = 1
damage_type = bullet
```

An explosion has a blast, fragments or both, and one with neither fails the load. Each part requires a `damage_type`,
which the game must declare.

### Blast

- A blast reaches every `BlastTarget` within its radius at once. Its power and impulse are three times weaker at the
  radius than at the centre.
- It is traced to five fixed points on a body, so a body half behind a wall takes half the blast. X-Ray draws the points
  at random.
- Each level face on the way takes a share by its material's shoot factor, as it does of a bullet: a bush shelters no
  one and stone does. Bodies and obstacles shelter nothing.
- A body is thrown away from the blast and up by `up_throw`, at twice the definition's `impulse`. At X-Ray's impulse,
  which moves only the actor among the living, a grenade would knock down only those it kills. The power is as
  configured.

### Fragments

- Each fragment is a `Bullet` whose `BulletSource` is the entity that exploded, so it slows, falls, ricochets, sticks
  and pierces as a round does, and is saved in flight. It flies from the tick of the explosion.
- Every direction is as likely, drawn from the explosion's own random stream. X-Ray's draw favours the z axis.
- It hits whoever set off the explosion too, and the player without fail. X-Ray's fragments pass through the thrower for
  their first 3 m.

### Look and sound

- `particles` play once where the explosion went off, and `light` fades out over its `time`. The step only reports each
  explosion that went off, and presentation shows it by the definition.
- `sound` becomes a `SoundCue` of the kind `Explosion`, credited to whoever set it off, so creatures hear it.

Decals and the shake of the camera are not built.

## Projectiles

A `Projectile` is the flight of an object that something threw or launched. A `projectile` definition describes it, and
each entity that flies names one. `ProjectileDefinitions` holds them by entity. Its end sets off the entity's explosion,
if it has one: a grenade explodes, a bolt only goes.

```ltx
[entity.grenade_f1]
projectile = grenade_f1
explosion = grenade_f1

[projectile.grenade_f1]
radius = 0.05
bounciness = 0.3
friction = 0.5
spin = 450
detonation_power = 200

[projectile.grenade_f1.fuse]
time = 2.5

[projectile.rocket]
visual = weapons\rocket
radius = 0.05
is_facing_flight = true

[projectile.rocket.trail]
sound = rocket_flight

[projectile.rocket.engine]
time = 3
acceleration = 40

[projectile.rocket.engine.trail]
particles = weapons\rpg_trail_00
particles_offset = 1

[projectile.rocket.engine.trail.light]
color = 0.6, 0.5, 0.3
range = 15
```

- An entity with an item flies as its item looks. `visual` gives any other its model, such as a launcher's rocket.
- It flies as a ball swept through the level, obstacles and creatures' bodies, not as a body of the physics engine as in
  X-Ray. Its row and its object's place are all a save needs, and a replay flies it the same.
- It bounces by `bounciness` and slows along a surface by `friction`. It comes to rest on ground that is not too steep,
  or once it has stayed about one place for a quarter of a second, as in a ditch, and falls on when what it lies on
  goes. It passes through its owner until it first hits something, and never rests on a creature.
- The `fuse` ends it a `time` after the throw, `on_contact` with the first thing it hits, or by whichever comes first. A
  fuse with neither fails the load. Times count in whole ticks.
- An `engine` burns for its `time` from the throw: it accelerates the projectile along its flight and lifts it against
  gravity. From a standstill it pushes where the projectile points. With `is_facing_flight` it points along its flight
  and `spin` rolls it; otherwise `spin` tumbles it.
- A `trail` is what it takes with it over its whole flight, and an engine's `trail` what it takes while the engine
  burns: `particles` left `particles_offset` metres behind its centre, a `light` with shadows, and a looped `sound`. The
  step reads none of it: presentation shows it by the definition. Creatures do not hear the sound.
- `Projectile::weapon` is what launched it, `None` for a thrown one, so presentation can draw it from that weapon.
- `ProjectileDefinition::find_launch_direction` gives the direction in which it leaves to pass through a point, by the
  lower of the two arcs that do. One with an engine flies no arc and has none.
- A blast's hit of `detonation_power` or more sets it off at the next step, credited to whoever set off the blast.
- One that leaves the level's bounds (open above) or the physics world goes without exploding.

`Projectiles::step` returns the objects that moved and those that ended, and the caller moves and releases them.

## Strikes

A `Strike` ([xrf-game-contract](../xrf-game-contract/README.md)) is a knife's slash or stab as it lands.
`Strikes::find_targets` returns the body parts that it hits, one of each creature, with the share of the hit that each
takes:

- The body straight ahead comes first, hit where the aim meets it. Then come the others whose parts have their centre
  in reach, nearest the aim first, each by its part nearest the aim, up to the strike's `max_targets`.
- The level stops a strike on its way to a part, but for the faces that every bullet passes, such as a bush. Bodies do
  not shelter one another.
- It lands at once, draws nothing at random and never hits who strikes. A body lying dead takes a place among the
  targets, as it stops a bullet.

X-Ray fires a short bullet at each target instead, and at the body straight ahead alone where there is one. The hits
here have no bullet, so they pierce no armour, and a strike goes on to its other targets.

## Checks

Run `cargo test --locked -p xrf-game-ballistics` from the repository root.
