<!-- @reference -->

## Result

```txt
Version: 1
Game: Call of Pripyat
Materials count: 63, dynamic: 29
Pairs count: 1421, inheriting: 984
```

`gamemtl.xr` describes the materials of surfaces, such as wood or metal, and pairs of them. A pair decides what is heard
and seen when two materials meet, such as a boot on gravel.

- `Game` is the game whose format the file has. The engine reads ammunition, artefacts and the protection of bones
  differently for each.
- `dynamic` counts the materials for objects that move and their bones.
- `inheriting` counts the pairs that take a part of their effects from another pair.

To check the materials against the sounds, textures and models of a game, run the
[`materials`](/cli/guides/gamedata-rules#materials) check of `xray-gamedata verify`.
