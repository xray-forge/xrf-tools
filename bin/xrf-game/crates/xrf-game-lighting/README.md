# xrf-game-lighting

Lights of placed objects. A lamp is a prop whose placement has a `LightPart`: a main light, either a point or a spot,
and an `AmbientLightPart` for the glow around it.

`LightPart::create_light` gives the renderer's `ObjectLight` at the object's place. The renderer then finds the bone in
the object's visual, the colour animation in `lanims.xr` and the projector among the textures, as it does for a lamp of
an X-Ray spawn (`CHangingLamp`).

A light belongs to the level: it is made when the level is drawn and stays where the placement puts it. So an object
that is carried or walks has none, and one that is removed in play leaves its light on.

## Checks

Run `cargo test --locked -p xrf-game-lighting`.
