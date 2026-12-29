# Edit particles

All particle effects of a game are in one file, `particles.xr`. An effect draws one kind of particle, and a group plays
several effects together. The [`particle`](/cli/xray-particle/) commands show them and convert the file to text and
back.

## Look something up

```powershell
xrf-cli xray-particle list ./gamedata/particles.xr --kind group --name campfire
xrf-cli xray-particle inspect ./gamedata/particles.xr --name explosions\campfire_boar_grill
```

```txt
group explosions\campfire_boar_grill
  time limit: none, loops
  effects: 5
    0. explosions\effects\campfire_boar_grill_smoke from 0 s to 0 s (Enabled)
    1. explosions\effects\campfire_boar_grill_sparks from 0.5 s to 0 s (Enabled)
```

`list` finds effects and groups by a part of their name. `inspect` needs the whole name, and shows everything about it.

To find what uses a texture, a shader or an effect, give its whole name, with the directory:

```powershell
xrf-cli xray-particle find ./gamedata/particles.xr --texture pfx\pfx_splash_02
xrf-cli xray-particle find ./gamedata/particles.xr --effect explosions\effects\campfire_sparks
```

## Change an effect

Unpack the file to text:

```powershell
xrf-cli xray-particle unpack ./gamedata/particles.xr --dest ./particles
```

If the directory exists, the command stops. `--force` replaces it, with all your changes in it.

In `effects.ltx`, an effect is a section with its name, and more sections with the same name and an ending:

```ini
[explosions\effects\campfire_boar_grill_sparks]
name = explosions\effects\campfire_boar_grill_sparks
max_particles = 20

[explosions\effects\campfire_boar_grill_sparks.sprite]
shader_name = particles\alpha_add
texture_name = pfx\pfx_ani-fire01.bmp
```

`.sprite` has the texture and the shader, `.frame` the frames of an animated texture, and `.action.0`, `.action.1` and
so on say how the particles appear, move and vanish. To add an effect, copy all its sections, and change the name in
their headers and in the field `name`.

If you rename or delete an effect, change the groups that play it too. No check reports a group whose effect is missing;
`xray-particle find --effect` finds the groups.

Change `effects.ltx` or `groups.ltx`, then check the directory and pack it again:

```powershell
xrf-cli xray-particle verify ./particles --unpacked
xrf-cli xray-particle pack ./particles --dest ./gamedata/particles.xr --force
```

`--force` replaces the file of the game, so keep a copy of it.

## Check the result

`xray-particle verify` only tells whether the file can be read. To check that the textures exist, and that configs and
levels find their effects:

```powershell
xrf-cli xray-gamedata verify ./gamedata --checks particles,particles-usage
```

Then look at the effect in the game.
