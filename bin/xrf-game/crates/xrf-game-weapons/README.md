# xrf-game-weapons

Firearms as monolith's `CWeapon`, `CWeaponMagazined`, `CWeaponShotgun` and `CWeaponBM16` model them.

## Kinds and configs

- **Kinds** (`WeaponKind`, by the section's `class`): magazine rifles and pistols (without the grenade launcher),
  shotguns that may load one cartridge at a time (`tri_state_reload`), and the double-barrelled shotgun.
- **`WeaponConfigs`** reads:
  - every firearm section (`WeaponConfig`): rate of fire and burst rate, fire modes, magazine, ammo classes, the
    misfire curve, wear per shot, addons ([xrf-weapon](../../../../crates/xrf-weapon/README.md)), sounds, flame and
    flash, recoil, and ballistics (dispersion, hit power by difficulty, impulse, range, bullet speed, crosshair
    inertia, piercing, the chance to hit the player and the holder's dispersion factors);
  - each HUD section the firearms name (`WeaponHudConfig`): the first-person model and its `anm_*` motions;
  - each ammo section they load (`AmmoConfig`): the cartridge factors, piercing, pellets, wear and ricochet;
  - `[actor]`'s own dispersion (`ShooterAccuracy`).
- **HUD motions** are timed as X-Ray's `CHudItem::PlayHUDMotion` times them. A motion that holds at its end lasts its
  length over its rate, minus the line's early end; a looping one never ends a state. An alias plays its base motion or
  `hand_idle_doun`, plus numbered variants 1 to 8 drawn at random. Timing uses the hands from `[actor_hud_05]`, read
  once per game, so an outfit's own hands are drawn but never change timing.

## The system

`Weapons` is a loop system for the firearm of every holder.

- **The inventory** is a `HolderInventory` that the caller passes in `WeaponsContext`, as health reads
  `CreatureEquipment`. It answers the item in a holder's hand, what the holder carries in box search order, an ammo
  section's `box_size`, and gives a new full box to the holder. The crate depends on no inventory crate. A box's rounds
  stay in the registry's ammo row, which the weapons system empties and refills itself.
- **The hand** follows the item the holder's inventory reports in hand. A firearm leaving the hand hides first, then the
  new one shows. The state machine (`WeaponState`) covers showing, idle, fire, reload, hiding, switching mode, and
  starting and ending aim. Each state ends when its HUD motion ends, on the system's own microsecond clock, never on
  presentation's.
- **Commands** are the contract's `WeaponCommand`: trigger and sights pressed or released, reload, next ammo type, next
  or previous fire mode. They arrive with the step that acts on them, per holder, in the order given. A command the
  weapon cannot act on at that moment is ignored, as X-Ray ignores a key. Commands to a creature that is not a holder
  are dropped.
- **Firing** runs at the configured rate (the burst rate within a burst), wears the weapon's condition by the round's
  `impair`, and draws a misfire from the condition curve. A jammed weapon clicks until a reload clears it. Each round
  fired leaves as a `Shot` ([xrf-game-contract](../xrf-game-contract/README.md)) aimed from the shooter's eye, with its
  pellets, dispersion, speed, hit power, impulse, range and piercing. The player's hit power is the game's
  `Difficulty`'s, which the step's context carries; every other holder's is the master's, as monolith's NPCs fire.
- **Dispersion** eases as X-Ray's `CFireDispertionController` does, at the weapon's `crosshair_inertion`, toward the
  weapon's base (widened by wear) plus the holder's. Aiming holds it at `disp_aim`; otherwise turning, speed, moving
  fast, standing, crouching and buckshot scale `disp_base`. A shot uses the current target value, not the eased one the
  crosshair shows.
- **Recoil** follows X-Ray's `CWeaponShotEffector`: each shot climbs the view by the weapon's `cam_*` values (or
  `zoom_cam_*` while aiming) times the round's `k_cam_dispersion`, more with each shot of a burst, and swings it
  sideways. A returning recoil relaxes back; one that never returns (`cam_return = 0`, as most of Anomaly's) ends with
  each shot unless firing single shots. Each step's turn goes onto the holder's `ViewState`.
- **Ammo** lives in the registry's weapon row (rounds and one ammo type). A reload draws from the player's ammo boxes of
  that type, discards emptied boxes, and first unloads rounds of another type into boxes.
  - A living holder with infinite ammo (every stalker) fills the magazine from nothing with any round that
    `can_be_unlimited`, returns the rounds it held to its boxes, and makes no new box.
  - Shotguns load one cartridge at a time when `tri_state_reload` says so; the tube holds one ammo type, where X-Ray
    would stack both. The BM16 plays its own sound when reloading a single barrel.
- **Sounds** are chosen in the step as monolith's `PlaySound` does, the actor's variant first (`snd_shoot_actor_first`,
  `snd_shoot_actor`, then `snd_shoot`, and likewise for misfire, empty, reload, draw, holster, mode switch and the
  shotgun's open, add and close). Every layer of a layered line plays at once, with one numbered variant drawn per
  layer, as `SoundCue`s ([xrf-game-contract](../xrf-game-contract/README.md)) at the holder's head. Each cue's
  `SoundKind` follows its event: a draw, a holster, a shot, an empty click, or a reload for any other handling.
- **Random draws** (motion variants, misfires, recoil) come from the game's keyed random streams.
- **Hooks:** the `weapon.misfire` modifier changes a shot's misfire chance. Scripts hear each `WeaponEvent` after the
  step, not from inside it.

## Not modelled

Knives, grenades, binoculars and the grenade launcher; NPCs' firearms; addons beyond their statuses (so no addon
dispersion factors); sound delays, exclusive stops and silenced shots. Bullets and hits belong to
[xrf-game-ballistics](../xrf-game-ballistics/README.md) and [xrf-game-health](../xrf-game-health/README.md).

## Checks

Run `cargo test --locked -p xrf-game-weapons` from the repository root.
