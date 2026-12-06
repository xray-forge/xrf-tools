# xrf-game-ballistics

Bullets flown in the game loop as X-Ray's single-player bullet manager flies them, so a replay flies them alike.

- **Shots** (`xrf-game-combat`'s `Shot`) are rounds leaving a barrel: where from and toward (`ShotAim`), the
  dispersion each pellet draws from, and the speed, power, impulse, range and piercing each carries. Each pellet leaves turned off its aim by an
  angle drawn about normally with a third of the dispersion as its deviation, cut at the dispersion (`random_dir`).
- **Flight** (`Bullet`, `BulletTrajectory`) follows X-Ray's trajectory: air resistance (`[bullet_manager]`
  `air_resistance_k`, not the round's own) takes the start velocity down linearly until the bullet only falls on with
  what it has left. Each step traces the arc in straight lines that stray no more than a tenth of a metre from it and
  stop short of the range left. A bullet falls out of the flight once slower than a metre a second, past its range,
  out of the level's box (open above), stuck, or after its trajectory started again 32 times in a step.
- **Hits** (`BulletHit`) are the level's faces and the bodies' bone shapes a traced line crosses, merged nearest first
  (a face before a shape as far), each by its game material (`BulletMaterials`, from `gamemtl.xr`): a material of no
  shoot factor lets the bullet pass; else it ricochets by a draw against how near its reflected way turned within ten
  degrees stays to its own, once at most and unless the material or round forbids it; it sticks when its piercing
  falls short of the material's; or it pierces, keeping the share of its piercing left, its way bent within two
  degrees. A bullet that went in by a face's front loses speed by the material's density until it meets another face;
  a body leaves that alone. Its trajectory starts again where it met the surface. The hit strikes with its power by the
  speed it kept and the impulse of the speed it lost.
- **Bodies** come from the caller as `BulletTargets` (`()` for none), each meeting a `BodyRayHit`: the object and bone
  (`BulletTarget`, which the hit names), its distance along the line, the bone's material and the shape's centre, from
  which the hit's normal runs to the point. The shooter's body is left out while the bullet has flown under 3 m
  (`parent_ignore_distance`).
- The draws come from one stream a tick keyed by the game seed.
