# xrf-game-combat

The words weapons, ballistics and health share, so none depends on another: the shots a weapon fires and the hits a
creature takes. Game crates under `bin/xrf-game` may depend on it beside `xrf-game-loop`, `xrf-game-objects` and
`xrf-game-world`. It holds data only, no system.

- **Shots** (`Shot`): a round leaving a barrel, as `CShootingObject::FireBullet` gets it: its weapon and shooter, its
  ammo section, its aim (`ShotAim`, the engine-space origin and unit direction the holder fires along), the dispersion
  each of its pellets draws from, and the speed, power, impulse, range and piercing of each, the round's factors
  applied. The weapon fills the aim from its holder's eye, so a shot needs nothing else to fly.
- **Hits** (`Hit`): what a creature takes, `SHit` as `CEntityAlive::Hit` receives it: the target, the object whose shot
  or blow it is, the weapon when one struck, the struck bone's name (none for a hit on no bone, `BI_NONE`), the kind,
  the power and the armour piercing.
- **Views** (`ViewState`): a creature's look beyond where its controller faces it, the turn recoil gave its eye, as
  `CActor::update_camera` turns the camera. Game state, so a kick changes aim with no presentation; presentation only
  draws it between ticks (`lerp`).
- **Hit kinds** (`HitKind`): `ALife::EHitType` in its order, each naming the immunity that weakens it, the outfit
  protection against it, and whether it scales by the bone, wounds and harms at all.
