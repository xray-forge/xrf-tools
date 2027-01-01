# xrf-game-weapons

Weapons held in the hands: their definitions, how they fire, reload and jam, are thrown or strike, and what the hands
and the ear are given of it. They behave as in X-Ray, but no type or field names a sort of weapon: a rifle, a pump
shotgun, a double barrel, a grenade and a knife differ by what their definitions give alone.

## Definitions

A weapon is a `[weapon.<name>]` and a round an `[ammo.<name>]`, and an entity refers to either beside its item. A
weapon names the `[weapon_hud.<name>]` that draws it in the player's hands, and several weapons may share one. It
attacks in one way, which is a part of it: a `gun` fires the ammo that it names by entity, a [`throw`](#throwing) has
the weapon leave the hand, and a [`strike`](#strikes) hits what is near.
[xrf-definition](../../../../crates/xrf-definition/README.md) has the syntax:

```ini
[weapon.wpn_ak74]
hud = wpn_ak74_hud

[weapon.wpn_ak74.gun]
ammo = ammo_5_45x39_fmj, ammo_5_45x39_ap
magazine_size = 30

[weapon.wpn_ak74.gun.fire]
rate = 570
modes = single, automatic

[weapon.wpn_ak74.gun.bullet]
speed = 550
distance = 200
hit_power = 0.31
impulse = 100

[weapon.wpn_ak74.gun.dispersion]
base = 0.33
holder.base = 0.5

[weapon.wpn_ak74.gun.recoil]
relax_speed = 10
dispersion = 1
max_vertical = 50
max_horizontal = 5
step_horizontal = 0.35

[weapon.wpn_ak74.gun.misfire]
start_condition = 0.6
end_probability = 0.043

[weapon.wpn_ak74.gun.wear]
first_shot = 0.001

[weapon.wpn_ak74.gun.muzzle]
flame = weapons\generic_weapon05
smoke = weapons\generic_shoot_00
light.color = 0.6, 0.5, 0.3
light.range = 5
light.time = 0.2

[weapon.wpn_ak74.sounds]
draw = weapons.ak74.draw
shot = weapons.ak74.shot
empty_click = weapons.ak_empty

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

[weapon_hud.wpn_ak74_hud.empty_motions]
reload.motion = ak74_reload_empty

[ammo.ammo_5_45x39_ap]
damage_type = bullet
armor_piercing = 0.65
```

Of a `gun`:

- A mode is `single`, `automatic` or the number of shots in a burst. A gun has at least one, and a new gun starts in the
  last.
- A reload fills the gun at once. With `reload.is_by_round` it opens the gun, loads one round at a time and closes it,
  and the trigger stops it early.
- Angles are in degrees and rates in rounds a minute. `aim_recoil` holds only the values that differ while aiming.
- `hit_power` is the damage of a shot, the same for every holder. What the player deals is multiplied by the game's
  `damage_dealt`.
- `damage_type` is the damage type of a round's bullets. A round without one hurts nobody, which the load warns of.
- A round with a `projectile` launches that entity in place of bullets ([Launchers](#launchers)).
- `muzzle` is the flame, smoke and flash of a shot, at the hud's `fire_point`. Each may be left out.
  `suppressed_muzzle` is the same of a suppressed shot, which has none of `muzzle`.
- `is_suppressed` says that a part built into the gun suppresses every shot.
- An `[ammo.<name>]` field left out does not change the shot.

Of every weapon:

- What fits a weapon is not here: scopes, silencers and launchers are items in the slots of the weapon's item
  ([attachments](../xrf-game-inventory/README.md#attachments)). What they do is in [Attachments](#attachments).
- `sight` is what the weapon itself is aimed through, its open sights or a scope built in
  ([Sights](#sights)). Without one, aiming magnifies nothing.
- `sounds` names a `sound` definition for each action of the weapon
  ([xrf-sound-definition](../../../../crates/xrf-sound-definition/README.md)). `sounds.player` holds the sounds that
  differ in the player's hands. Without a `suppressed_shot`, a suppressed shot sounds as any other.
- `placement` places the hands before the eye and the weapon on the hands, in metres and degrees. `rest_offset` and
  `aim_offset` move the hands, with rotations in radians.
- `motions` has a field for each action. `motion` is the motion of the hands, and `item_motion` that of the weapon
  model, by default of the same name. `empty_motions` and `last_round_motions` hold the ones that differ with nothing
  loaded and with one round left, the last shot among them. An action of one of these goes before any of `motions`.
- The two motions start together and each plays at its own length. The hands' one ends the action, so a weapon's motion
  that is longer is cut. Where the model lacks the motion, it plays its `idle`, so write `item_motion = idle` for a
  weapon that keeps still. `xrf-game validate-configs` tells of both, a frame's difference aside.
- In a glTF file, a clip's name begins with the `prefix` of its `clip_set`, and the name here is without it. The clips
  of a weapon and of its hands may so have one name here and two names in Blender, where both files can be open
  together.
- A reload that puts in one round alone, as into one of two barrels, plays `motions.reload_one` where the hud has it,
  and then the sound `reload_one`.
- A weapon fails to load without a way to attack or with two, and with an unknown ammo, hud or sound. So does a gun
  without ammo or a fire mode.

## Launchers

A launcher is a gun whose rounds name a projectile. It has a `launch` in place of a `bullet`, and one that also takes
rounds with bullets has both:

```ini
[weapon.wpn_rg-6.gun]
ammo = ammo_vog-25
magazine_size = 6

[weapon.wpn_rg-6.gun.launch]
speed = 32
is_drop_compensated = true

[ammo.ammo_vog-25]
projectile = wpn_fake_missile
```

- The `projectile` is an entity that flies ([projectiles](../xrf-game-ballistics/README.md#projectiles)). How it flies,
  looks and explodes is its own, so one launcher fires whatever rounds it takes.
- It leaves the holder's eye along the aim at `speed`, without dispersion, and counts as a shot in all else: the rate,
  the recoil, the wear, the jam and the sounds.
- With `is_drop_compensated` an aimed weapon is raised by itself, so that the projectile comes down where the holder
  looks, up to 300 m away.
- A gun fails to load without the `bullet` or the `launch` that one of its rounds needs, and so does a round whose
  projectile never flies.
- An item's [`loaded_nodes`](../xrf-game-inventory/README.md#attachments) show a rocket in the tube.

## Second attacks

A weapon may have a second attack that the player switches to and back, as a grenade launcher under its barrel. It is a
`[weapon.<name>]` of its own, with its own `gun` or `strike` and sounds, and either the weapon has it built in or an
attachment brings it:

```ini
[weapon.wpn_groza]
secondary = wpn_groza_launcher

[weapon_attachment.grenade_launcher]
secondary = grenade_launcher

[weapon.grenade_launcher.gun]
ammo = ammo_vog-25
magazine_size = 1
reload.is_automatic = true
launch.speed = 77

[weapon.wpn_ak74]
fitted_secondary.hud = wpn_ak74_hud_with_launcher
fitted_secondary.secondary_hud = wpn_ak74_hud_launcher
fitted_secondary.sounds.reload = weapons.ak74.launcher_reload
```

- A weapon has one second attack at a time. That of the first attachment to have one comes before a built-in one. The
  attachment may be fitted in the weapon itself or in another attachment of it, as in an adapter.
- One that is a [strike](#strikes) is made at once where another would be switched to, and the weapon stays in its own
  attack: a bayonet stabs and the rifle goes on firing.
- The magazine of a fitted one is the attachment's own row in the registry. That of a built-in one is a row of the
  weapon beside its own (`ObjectMagazine`).
- An attachment that comes off a weapon is unloaded, whether it is moved, dropped or replaced: its rounds go to the
  boxes of who has it, else of who had it (`Weapons::settle_transfers`), and stay in it only where neither lives.
- A weapon is drawn again in the attack it was last in, and in its own once it has changed hands.
- The weapon that has it is held and aimed the same in both attacks: `aim` and `hud_field_of_view` of a second attack
  are not used. It is aimed by its own `sight`, else by the weapon's own, never through a fitted scope.
- It wears by its own `wear`: the attachment that brings it, or the weapon it is built into. It never jams, and a jam of
  the weapon waits until the player is back at the weapon's own attack. It stays in the last of its fire modes.
- What is fitted to the weapon does not act on it: a silencer on the barrel suppresses no grenade.
- `fitted_secondary` says how the hands hold and load the weapon with an attachment that has a second attack, since
  that differs by weapon. What it leaves out is the weapon's own `hud`, and the attachment's own sound.
- `motions.switch_attack` of the hud and `sounds.switch_attack` belong to the attack that is switched **to**. Without
  the motion it is switched at once.
- `reload.is_automatic` reloads an empty weapon after its shot, and at a pull of the trigger.
- A second attack needs no `hud` unless it is built in and looks different. One with a `secondary` of its own fails to
  load.

## Throwing

A grenade and a bolt are weapons that leave the hand themselves. One has a `throw` in place of a `gun`, and its entity
is also a [projectile](../xrf-game-ballistics/README.md#projectiles):

```ini
[entity.grenade_f1]
item = grenade_f1
weapon = grenade_f1
projectile = grenade_f1
explosion = grenade_f1

[weapon.grenade_f1]
hud = grenade_f1_hud
sounds.throw_start = weapons.generic_checkout

[weapon.grenade_f1.throw]
speed = 25

[weapon.grenade_f1.throw.charge]
start_speed = 10
full_speed = 30
time = 1
```

- The trigger readies the weapon and throws it at `speed`. Held back by the aim control, it leaves on release, at a
  speed that grows from `start_speed` to `full_speed` over `time`. Without a `charge` only the trigger throws.
- The motions are `throw_start`, `throw_hold` and `throw`. The weapon leaves at the first mark after the start of
  `throw`, else at its end, and at once without the motion.
- It leaves the holder's eye along the aim, with the holder's own speed added, and its fuse starts there.
- The thrown item is used up, and the inventory puts the next one in the hand. With `is_unlimited` the holder keeps it,
  as a bolt.
- A readied weapon goes back when the holder switches to another, is knocked down or has its controls taken away, as by
  a menu (`WeaponCommand::ReleaseAll`). A holder that dies drops it live.
- A weapon with a `throw` fails to load with a `secondary`, without a projectile, or as a second attack.

## Strikes

A knife hits whoever is near, without a bullet. It has a `strike` in place of a `gun`, the same `hit` and `reach` that a
monster's attack is made of ([xrf-game-behaviour](../xrf-game-behaviour/README.md#monsters)):

```ini
[weapon.wpn_knife]
hud = wpn_knife_hud
secondary = wpn_knife_stab
sounds.strike = weapons.knife

[weapon.wpn_knife.strike]
hit.damage_type = cut
hit.power = 1
hit.impulse = 10
hit.direction = 0, 0, 1
reach.distance = 1.7
reach.min_yaw = -0.43
reach.max_yaw = 0.43
max_targets = 3
next_target_share = 0.75

[weapon.wpn_knife_stab.strike]
hit.damage_type = cut
hit.power = 3
hit.impulse = 100
hit.direction = 0, 0, 1
reach.distance = 1.25
```

- The trigger strikes once a press. The aim control and the switch of attacks both make the second attack where that is
  a strike too.
- The motions are `strike` and then `strike_end`, which draws the weapon back, and `secondary_strike` and
  `secondary_strike_end` for the second attack. All are of the hud that the weapon is held by, so the hud of a rifle has
  the motion of its bayonet. The strike lands at the first mark after the start of its motion, else at its end, and at
  once without the motion. Nothing else is done with the weapon meanwhile.
- `reach` is measured from the holder's eye and the way it looks, with angles in radians.
  [Strikes](../xrf-game-ballistics/README.md#strikes) says whom it hits: up to `max_targets`, each taking
  `next_target_share` of the hit of the one before.
- A strike that has not landed is taken back as a throw is, and hits nobody.
- It uses nothing up: it needs no ammo, never jams and does not wear the weapon.

## Attachments

An item changes the weapon it is fitted in by two things, and neither names a sort of weapon or a slot:

```ini
[slot.muzzle]
order = 200
takes = muzzle_device
worn_share = full

[item.suppressor]
type = attachment
equip_types = muzzle_device
gear.modifiers.1 = { attribute = weapon_hit_power, operation = multiply, magnitude = 0.8 }
gear.modifiers.2 = { attribute = weapon_recoil, operation = multiply, magnitude = 0.8 }

[weapon_attachment.suppressor]
is_suppressing = true

[entity.suppressor]
item = suppressor
weapon_attachment = suppressor
```

- **Numbers** are attributes ([xrf-game-attributes](../xrf-game-attributes/README.md)), which `WeaponAttribute`
  declares: `weapon_hit_power`, `weapon_impulse`, `weapon_bullet_speed`, `weapon_dispersion`, `weapon_recoil` and
  `weapon_recoil_increment`. The weapon's definition is the base. An amount added to one of the last three is in
  degrees. A strike has the first two alone.
- A weapon wears what is in its slots with a `worn_share`, as a creature wears its gear. What the holder wears and its
  timed effects modify the weapon in its hand too, so an outfit may steady it and a drug may shake it. What
  is fitted in one weapon never changes another that the holder wears.
- `WeaponModifiers` reads them whenever a value is needed and keeps nothing.
- **Anything else** an attachment does is a field of its `[weapon_attachment.<name>]`. `is_suppressing` gives the shots
  the weapon's suppressed sounds and muzzle effects, and creatures hear that sound as far as it carries. `sight` is
  that of a scope, and `secondary` is a [second attack](#second-attacks).

## Sights

A weapon and an attachment say what is seen through them by the same `sight`:

```ini
[weapon_attachment.scope]
sight.magnification = 8
sight.zoom.least_magnification = 2
sight.zoom.steps = 3
```

- The first fitted item with a sight is aimed through instead of the weapon's own (`Weapons::find_sight`).
- `magnification` is how many times larger things look, whatever the view's own angle is.
- `zoom` lets the holder change it, by steps that each change the size by the same share. The weapon in hand keeps the
  step until it is put away or another sight is fitted, which comes zoomed in. A least magnification not below the
  greatest fails to load.

## Configs

`WeaponConfigs` is made once a game from these definitions, and from the dispersion in `[actor]` of the tree's configs.
It holds angles in radians and rates in seconds a shot. A `WeaponConfigKey` names one attack of a weapon with what is
fitted in it, and `WeaponConfigs::find` returns its values, made beforehand for each attachment with a second attack.

HUD motions are timed as X-Ray's `CHudItem::PlayHUDMotion` times them:

- A motion that holds at its end lasts its length over its rate, minus its `early_end`. A looping one never ends a
  state. A draw, a holster, a reload, a shot, a throw, a strike, a switch of the attack or the fire mode, or a move of
  the sights is over at once without a motion that ends.
- The hands play the motion of the given name or one of its numbered variants 1 to 8, drawn at random. A motion the
  hands lack is a config issue, and `hand_idle_doun` plays instead.
- The timing always uses the hands of `[actor_hud_05]`. An outfit's own hands are drawn but never change it.

## The system

`Weapons::step` runs the weapon of every `WeaponHolder`, the player and others alike.

- **Inventory:** the caller passes a `HolderInventory`, so the crate depends on no inventory crate. The rounds of a box
  stay in the registry's ammo row, which the weapons empty and refill themselves.
- **Hand:** the drawn weapon follows the item in the holder's hand. A weapon that leaves the hand hides first, and then
  the new one shows. Each `WeaponState` ends with its HUD motion, on the system's own microsecond clock and never on
  presentation's.
- **Commands** (`WeaponCommand`) apply per holder in the order given. A command the weapon cannot follow at that moment
  is ignored, as X-Ray ignores a key, and so is one for a creature that is no holder.
- **Attack:** the hand keeps which `WeaponAttack` the trigger fires. Only an idle weapon is switched, which lowers it
  from the sights, and it is drawn again in the attack it was last in. Taking off the attachment of the attack in use
  puts the weapon back to its own.
- **Firing** runs at the configured rate, or at the burst rate within a burst. A shot wears the weapon by the round's
  `wear_factor` and may misfire by its condition. A jammed weapon clicks until a reload clears it.
- **Shots:** each round leaves as a `Shot` ([xrf-game-contract](../xrf-game-contract/README.md)) from the holder's eye,
  by the [values](#values-of-an-attack) of the shot. A round
  with a projectile leaves as a `ProjectileLaunch`, which the game state makes an object of the level. A strike that
  lands is a `Strike`, whose targets the game state finds.
- **Attributes** of the weapon are read at each shot, and its dispersion at each step for the crosshair.
- **Dispersion** is that of the shot, with the holder's own share. Aiming fixes the share to
  `disp_aim`. Otherwise turning, speed, moving fast, standing, crouching and buckshot scale `disp_base`. The crosshair
  eases toward the sum over `dispersion.crosshair_time`, but a shot uses the sum itself. Only a holder with its own
  view, the player, has a crosshair.
- **Recoil** climbs and swings the holder's `ViewState` with each shot, scaled by the round's
  `camera_dispersion_factor`, and climbs more with each shot of a pull. A returning recoil relaxes back. One that never
  returns (`is_returning = false`, as for most weapons) ends when the pull stops, unless the last shot was in a
  single-shot mode.
- **Rate:** a gun fires on ticks alone, but each shot of a pull counts from when the one before was due, so the pull keeps
  the rate of its definition.
- **Ammo:** a reload takes rounds from the holder's boxes of the type, removes emptied boxes, and first unloads rounds
  of another type into boxes.
  - A living holder with unlimited ammo (every stalker) needs no box for a round that `can_be_unlimited`. The rounds it
    had loaded go to its boxes, without a new box.
  - A tube holds one ammo type, where X-Ray would stack several.
- **Sounds** come out as `SoundCue`s from 1.5 m above the holder's feet, one for each event. The player's own
  sounds come first. The `SoundKind` of a cue is a draw, a holster, a shot, a strike, an empty click, or a reload for
  any other handling.
- **Random draws** (motion variants, misfires, recoil) come from the game's keyed random streams.
- **Hooks:** the `weapon.misfire` modifier changes the misfire chance of a shot of the weapon's own attack, since a
  second attack never jams. Scripts receive each `WeaponEvent` after the step.

## Values of an attack

`ShotValues::weigh` and `StrikeValues::weigh` make every value of a shot or a strike. The weapon fires by them, so what
a read tells is what is fired. Each `AttackValue` has the base of the definition, the value now, and what changed it in
the order it applied:

1. the modifiers of the value's attribute, from what is fitted in the weapon, what the holder wears and timed effects:
   all that they add, then all their factors;
2. the round's factor;
3. for the dispersion, the wear of the weapon once the shot has worn it, then the holder's share;
4. for the hit power, `WeaponsContext::damage_dealt`, which counts for the player alone.

The armour piercing is the round's, scaled by the weapon. The flight distance is the weapon's, scaled by the round.
Neither has an attribute. A source that changes nothing is not listed.

The console's `weapon` shows them for the weapon in the player's hands. The inspector's Weapon section and `game_read`
`object` show them for any weapon and both of its attacks, as the creature that carries it would use it. One that no
creature carries is read as the player would use it. An attack that is not in use has no share of a holder in its
dispersion, since that comes from the stance and the movement of whoever has the weapon in hand. Both leave out a
script's `weapon.misfire` hook.

`WeaponConfig::get_time_of_shots` returns the seconds between the first and the last of a number of shots, and
`count_reloads` the reloads between them. The [time to kill](../../README.md#time-to-kill) is counted by both.

## Not modelled

What a scope changes of the view; sound delays and exclusive stops. Bullets and hits belong to
[xrf-game-ballistics](../xrf-game-ballistics/README.md) and [xrf-game-health](../xrf-game-health/README.md).

## Checks

Run `cargo test --locked -p xrf-game-weapons` from the repository root.
