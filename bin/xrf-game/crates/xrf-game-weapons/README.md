# xrf-game-weapons

Firearms as monolith's `CWeapon`, `CWeaponMagazined`, `CWeaponShotgun` and `CWeaponBM16` model them.

- **Kinds** (`WeaponKind`, by the section's `class`): magazined rifles and pistols (the grenade launcher left out),
  shotguns that may load a cartridge at a time (`tri_state_reload`), and the double-barrelled shotgun. Knives,
  binoculars and launchers are not modelled.
- **Configs:** `WeaponConfigs` reads every firearm section (`WeaponConfig`: rate of fire and the burst rate, fire modes,
  magazine, ammo classes, the misfire curve, wear a shot, addon statuses, sounds, flame and flash, recoil, and
  `WeaponBallistics`: dispersion, hit power by difficulty, impulse, range, bullet speed, crosshair inertion, the
  piercing factor and the holder's dispersion factors `WeaponPdm`), each hud section they name (`WeaponHudConfig`: the
  first-person model and its `anm_*` motions), each ammo section they load (`AmmoConfig`: `CCartridge`'s factors,
  piercing, pellets, wear and ricochet) and `[actor]`'s own dispersion (`ShooterAccuracy`).
- **Hud motions** are timed by the first-person hands as `CHudItem::PlayHUDMotion` times them: a motion holding at its
  end lasts its length over its own and the line's rate, less the line's early end; a looping one never ends a state.
  An alias plays its base or `hand_idle_doun`, plus numbered variants 1 to 8 a play draws one of. The hands are those
  `[actor_hud_05]` draws, read once at a new game (`HandsMotions`), so an outfit's own hands draw but never time.

## The system

`Weapons` is a loop system for the player's firearm, digested whole.

- **The hand** follows the inventory's slot in hand: a firearm no longer in it hides first, then the new one shows
  (`WeaponHand`, the state machine's `WeaponState`: showing, idle, fire, reload, hiding, switch mode, aim start and
  end). Each state ends on its hud motion's end on the system's own microsecond clock, never on presentation.
- **Commands** (`WeaponCommand`: the trigger and the sights pressed or let go, reload, the next ammo type, the fire mode
  forward or back) are always taken and wait for the next step, which acts on them in order; one the weapon cannot act
  on then is ignored, as X-Ray ignores a key.
- **Firing** runs the queue at the config's rate (the burst rate within a queue), wears the condition a shot by the
  round's `impair` and draws a misfire from the condition curve; a jammed weapon clicks until a reload clears it. Each
  round not misfired leaves as a `Shot` (`xrf-game-combat`) in the context: its pellets, the dispersion they draw from
  (the weapon's, worn by this shot, plus the holder's at once, never the crosshair's eased value), and the speed, hit
  power at the system's `WeaponDifficulty`, impulse, range and piercing of each, the round's factors applied; its aim
  is the shooter's eye and view (`WeaponShooter`).
- **Dispersion** (`WeaponDispersion`) eases as `CFireDispertionController` does, linearly at the weapon's
  `crosshair_inertion` seconds a radian, toward the weapon's base widened by wear plus the holder's from
  `CActor::GetWeaponAccuracy`: aiming holds it to `disp_aim`; else turning, speed, moving fast or standing, crouching
  and buckshot scale `disp_base`. The holder's movement is the context's `WeaponShooter`; the view's turning is the
  change of its eye's forward between steps.
- **Recoil** (`WeaponRecoil`) is `CWeaponShotEffector`'s: each shot climbs the view by the weapon's `CameraRecoil`
  (`cam_*`, or `zoom_cam_*` while aimed) times the round's `k_cam_dispersion`, more each shot of a pull, and swings it
  aside; a returning recoil relaxes back, one that never returns (`cam_return = 0`, most of Anomaly's) ends with each
  shot unless fired single-shot. Each step's turn goes onto the holder's `ViewState` row; draws come from domain
  `weapons.recoil` by shot and tick.
- **Ammo** is the registry's weapon row (rounds and one ammo type); a reload draws from the player's ammo boxes of that
  type by `ReloadMagazine`'s rules, an emptied box thrown away, and unloads rounds of another type into boxes first.
  A living holder whose trader row has infinite ammo (every stalker) loads a round that `can_be_unlimited` from
  nothing (`CWeapon::unlimited_ammo`): the magazine fills full, the rounds it held go back to the boxes carried and no
  new box is made. Shotguns load a cartridge at a time when `tri_state_reload` says so, the tube holding one type
  where X-Ray would stack both; the BM16 plays its own sound reloading a single barrel.
- **Draws** (motion variants, misfires) come from `RandomStream` domain `weapons`, one address each.
- **Sounds** are chosen in the step as monolith's `PlaySound` does, the actor's variant first (`snd_shoot_actor_first`,
  `snd_shoot_actor`, then `snd_shoot`; misfire, empty, reload, draw, holster, mode switch and the shotgun's open, add and
  close alike), every layer of a layered line at once, one numbered variant drawn per layer; they leave as `SoundCue`s
  of kind `Weapon` at the holder's head. Delays, exclusive stops and silenced shots are not modelled.
- **Hooks:** `WeaponHooks`' `weapon.misfire` modifies a shot's misfire chance. Scripts hear each `WeaponEvent` as the
  game's callbacks after the step, not from inside it.
- **Not modelled:** bullets and hits, NPCs' firearms, addons beyond the statuses read (and so their
  dispersion factors), the grenade launcher, knives, grenades and binoculars.

## Checks

Run `cargo test --locked -p xrf-game-weapons` from the repository root.
