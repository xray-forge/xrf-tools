# xrf-game-lighting

Lights of placed objects. A lamp is a prop whose placement has a `LightPart`: a main light, either a point or a spot,
and an `AmbientLightPart` for the glow around it.

`LightPart::create_light` gives the renderer's `ObjectLight`, which has no place of its own. The world then finds the
bone in the object's visual, the colour animation in `lanims.xr` and the projector among the textures, as it does for a
lamp of an X-Ray spawn (`CHangingLamp`).

A light belongs to its object. It is lit while the object is online and nobody holds it, moves with it, and goes when
the object does. The object needs no visual.

## Checks

Run `cargo test --locked -p xrf-game-lighting`.
