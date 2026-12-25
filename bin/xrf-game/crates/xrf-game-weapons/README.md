# xrf-game-weapons

Firearms as X-Ray's `CWeapon`, `CWeaponMagazined`, `CWeaponShotgun` and `CWeaponBM16` model them.

## Definitions

A firearm is its `[weapon.<name>]` and a round its `[ammo.<name>]`, each named as the item it is
([xrf-game-definition](../xrf-game-definition/README.md) has the syntax):

```ini
[weapon.wpn_ak74]
kind = magazined
ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap
magazine_size = 30

[weapon.wpn_ak74.fire]
rate = 570
modes = single, automatic

[weapon.wpn_ak74.bullet]
speed = 550
distance = 200
hit_power = 0.31
impulse = 100

[weapon.wpn_ak74.dispersion]
base = 0.33
holder.base = 0.5

[weapon.wpn_ak74.recoil]
relax_speed = 10
dispersion = 1
max_vertical = 50
max_horizontal = 5
step_horizontal = 0.35

[weapon.wpn_ak74.misfire]
start_condition = 0.6
end_probability = 0.043

[weapon.wpn_ak74.wear]
first_shot = 0.001

[weapon.wpn_ak74.addons]
grenade_launcher.fits.1.item = wpn_addon_grenade_launcher
grenade_launcher.fits.1.picture_x = 2.28
grenade_launcher.fits.1.picture_y = 0.42

[ammo.ammo_5_45x39_ap]
armor_piercing = 0.65
```

- `kind` (`WeaponKind`) is how it loads: `magazined` for rifles and pistols (without the grenade launcher), `shotgun`
  for one that may load a round at a time (`reload.is_by_round`), and `double_barrel`.
- A mode is `single`, `automatic` or the shots of a burst; a new weapon starts in the last.
- Angles are in degrees and rates in rounds a minute. `zoom_recoil` says only what differs down the sights.
- `hit_power` is the hardest difficulty's and every other holder's; an easier one may have its own.
- `addons` has a place for a `scope`, a `silencer` and a `grenade_launcher`. Each lists the items that fit, numbered
  from 1, with where the item's picture starts over the weapon's in inventory cells; or it says `is_built_in`, which
  leaves no room for others. A place left out takes nothing. `is_scope_own_model` marks a weapon whose scope draws as
  its own model.
- An `ammo` field left out changes nothing of the shot. A weapon that names no ammo, or ammo nothing defines, is
  refused, as is an addon no item defines.

`WeaponDefinitions` reads both and puts each under its config section, by which the game names items.

## Configs

- **`WeaponConfigs`** is what the system runs by, made once a game from the definitions and the tree's configs:
  - every firearm (`WeaponConfig`): its definition's values, angles in radians and rates in seconds a shot, its addons
    as [xrf-weapon](../../../../crates/xrf-weapon/README.md) dresses a model by them, and what is still its section's:
    aiming, sounds, flame and flash;
  - each HUD section the firearms name (`WeaponHudConfig`): the first-person model and its `anm_*` motions;
  - each round (`AmmoDefinition`);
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
  `wear_factor`, and draws a misfire from the condition curve. A jammed weapon clicks until a reload clears it. Each
  round fired leaves as a `Shot` ([xrf-game-contract](../xrf-game-contract/README.md)) aimed from the shooter's eye,
  with its pellets, dispersion, speed, hit power, impulse, range and piercing. The player's hit power is the game's
  `Difficulty`'s, which the step's context carries; every other holder's is the master's, as X-Ray's NPCs fire.
- **Dispersion** eases as X-Ray's `CFireDispertionController` does, at the weapon's `dispersion.crosshair_time`, toward
  the weapon's base (widened by wear) plus the holder's. Aiming holds it at `disp_aim`; otherwise turning, speed, moving
  fast, standing, crouching and buckshot scale `disp_base`. A shot uses the current target value, not the eased one the
  crosshair shows.
- **Recoil** follows X-Ray's `CWeaponShotEffector`: each shot climbs the view by the weapon's `recoil` (with
  `zoom_recoil` while aiming) times the round's `camera_dispersion_factor`, more with each shot of a burst, and swings
  it sideways. A returning recoil relaxes back; one that never returns (`is_returning = false`, as most weapons have it)
  ends with each shot unless firing single shots. Each step's turn goes onto the holder's `ViewState`.
- **Ammo** lives in the registry's weapon row (rounds and one ammo type). A reload draws from the player's ammo boxes of
  that type, discards emptied boxes, and first unloads rounds of another type into boxes.
  - A living holder with infinite ammo (every stalker) fills the magazine from nothing with any round that
    `can_be_unlimited`, returns the rounds it held to its boxes, and makes no new box.
  - Shotguns load one cartridge at a time when `reload.is_by_round` says so; the tube holds one ammo type, where X-Ray
    would stack both. The BM16 plays its own sound when reloading a single barrel.
- **Sounds** are chosen in the step as X-Ray's `PlaySound` does, the actor's variant first (`snd_shoot_actor_first`,
  `snd_shoot_actor`, then `snd_shoot`, and likewise for misfire, empty, reload, draw, holster, mode switch and the
  shotgun's open, add and close). Every layer of a layered line plays at once, with one numbered variant drawn per
  layer, as `SoundCue`s ([xrf-game-contract](../xrf-game-contract/README.md)) at the holder's head. Each cue's
  `SoundKind` follows its event: a draw, a holster, a shot, an empty click, or a reload for any other handling.
- **Random draws** (motion variants, misfires, recoil) come from the game's keyed random streams.
- **Hooks:** the `weapon.misfire` modifier changes a shot's misfire chance. Scripts hear each `WeaponEvent` after the
  step, not from inside it.

## Not modelled

Knives, grenades, binoculars and the grenade launcher; NPCs' firearms; attaching an addon, and what one changes
of the shot; sound delays, exclusive stops and silenced shots. Bullets and hits belong to
[xrf-game-ballistics](../xrf-game-ballistics/README.md) and [xrf-game-health](../xrf-game-health/README.md).

## Checks

Run `cargo test --locked -p xrf-game-weapons` from the repository root.
