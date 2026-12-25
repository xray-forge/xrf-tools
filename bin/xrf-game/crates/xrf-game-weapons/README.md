# xrf-game-weapons

Firearms as X-Ray's `CWeapon`, `CWeaponMagazined`, `CWeaponShotgun` and `CWeaponBM16` model them.

## Definitions

A firearm is its `[weapon.<name>]` and a round its `[ammo.<name>]`, each named as the item it is; how a firearm is drawn
in the player's hands is the `[weapon_hud.<name>]` it names, which several may share
([xrf-game-definition](../xrf-game-definition/README.md) has the syntax):

```ini
[weapon.wpn_ak74]
kind = magazined
ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap
magazine_size = 30
hud = wpn_ak74_hud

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

[weapon.wpn_ak74.muzzle]
flame = weapons\generic_weapon05
smoke = weapons\generic_shoot_00
light.color = 0.6, 0.5, 0.3
light.range = 5
light.time = 0.2

[weapon.wpn_ak74.sounds]
draw.1.files = weapons\ak74\ak74_draw
shot.1.files = weapons\ak74\ak74_shoot
shot.2.files = weapons\_distance_shooting_mid\ak_distant
empty_click.1.files = weapons\ak_empty
empty_click.1.volume = 0.7

[weapon_hud.wpn_ak74_hud]
visual = dynamics\weapons\wpn_ak74\wpn_ak74_hud.ogf

[weapon_hud.wpn_ak74_hud.placement]
hands.position = 0.0195, -0.00672, 0.15
hands.orientation = 2, 1.3198, -0.3
aim_offset.position = -0.07269, 0.04719, -0.19

[weapon_hud.wpn_ak74_hud.fire_point]
offset = 0, 0.042, 0.684

[weapon_hud.wpn_ak74_hud.motions]
draw.motion = ak74_draw
idle.motion = ak74_idle
shot.motion = ak74_shoot
reload.motion = ak74_reload
reload.speed = 1.538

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
- `aim` says whether it aims down the sights and how fast; `hud_field_of_view` is the view its model is seen through.
- `muzzle` is a shot's flame, smoke and flash, at the hud's `fire_point`. Each may be left out.
- `sounds` has a field for each thing the weapon does. Its layers, numbered from 1, all play at once, each one of its
  `files` at its `volume`. What differs in the player's hands is under `sounds.player`.
- `placement` stands the hands before the eye and the weapon on the hands, in metres and degrees; `rest_offset` and
  `aim_offset` move the hands, turns in radians.
- `motions` has a field for each thing the hands play. `motion` is the hands' and `item_motion` the weapon model's, the
  same name where left out. A field ending in `_empty` is for a weapon with nothing loaded, and one ending in a number
  is a double barrel's with that many rounds.
- An `ammo` field left out changes nothing of the shot. Refused: a weapon that names no ammo; ammo, a hud or an addon
  nothing defines; a sound layer with no files.

`WeaponDefinitions` reads all three, weapons and rounds put under their config section, by which the game names items.

## Configs

- **`WeaponConfigs`** is what the system runs by, made once a game from the definitions, but for the actor:
  - every firearm (`WeaponConfig`): its definition's values, angles in radians and rates in seconds a shot, and its
    addons as [xrf-weapon](../../../../crates/xrf-weapon/README.md) dresses a model by them;
  - each hud (`WeaponHudConfig`): the first-person model and its motions, timed by the hands. A motion the hands do not
    play is a config issue;
  - each round (`AmmoDefinition`);
  - `[actor]`'s own dispersion (`ShooterAccuracy`), from the tree's configs.
- **HUD motions** are timed as X-Ray's `CHudItem::PlayHUDMotion` times them. A motion that holds at its end lasts its
  length over its rate, minus its `early_end`; a looping one never ends a state. The hands' motion of the name plays, or
  `hand_idle_doun` where they lack it, or one of its numbered variants 1 to 8, drawn at random. Timing uses the hands
  from `[actor_hud_05]`, read once per game, so an outfit's own hands are drawn but never change timing.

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
- **Sounds** are chosen in the step as X-Ray's `PlaySound` does, the player's own first (`player.first_shot`,
  `player.shot`, then `shot`, and likewise for a misfire, an empty click, a reload, drawing and holstering). Every layer
  plays at once, one of its files drawn at random, as `SoundCue`s
  ([xrf-game-contract](../xrf-game-contract/README.md)) at the holder's head. Each cue's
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
