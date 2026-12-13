# xrf-game-combat

The types weapons, ballistics and health share, so none of them depends on another. The crate holds data only, with no
system. Game crates may depend on it alongside `xrf-game-loop`, `xrf-game-objects` and `xrf-game-world`.

- **`Shot`**: a round leaving a barrel, as X-Ray's `CShootingObject::FireBullet` receives it. It names the weapon,
  shooter and ammo section, the aim (`ShotAim`: origin and direction in engine space, filled from the holder's eye),
  the dispersion its pellets draw from, and each pellet's speed, power, impulse, range and piercing with the round's
  factors applied. A shot needs nothing else to fly.
- **`Hit`**: what a creature takes, as X-Ray's `SHit`. It names the target, the object that caused it, the weapon if
  any, the bone hit (none when no bone), the hit kind, the power and the armour piercing.
- **`ViewState`**: the extra turn recoil gives a creature's view, beyond where its controller faces it. It is game
  state, so a kick changes aim without presentation; presentation only interpolates it between ticks.
- **`HitKind`**: X-Ray's hit types in their order. Each names the immunity that weakens it and the outfit protection
  against it, and says whether it scales by bone, opens wounds and does harm at all.

## Checks

Run `cargo test --locked -p xrf-game-combat` from the repository root.
