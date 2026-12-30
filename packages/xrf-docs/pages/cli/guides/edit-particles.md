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

To find what uses a texture, a shader or an effect:

```powershell
xrf-cli xray-particle find ./gamedata/particles.xr --texture pfx\pfx_splash_02
xrf-cli xray-particle find ./gamedata/particles.xr --effect explosions\effects\campfire_sparks
```

## Change an effect

Unpack the file to text:

```powershell
xrf-cli xray-particle unpack ./gamedata/particles.xr --dest ./particles
```

Change `effects.ltx` or `groups.ltx` in the new directory, then check it and pack it again:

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
