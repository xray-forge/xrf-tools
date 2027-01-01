# xrf-particles

Simulates the effects and groups of a particle library as the engine does. The library itself is read and edited by
[xray-particles](../xray-particles/README.md).

## Play an effect

```rust,no_run
use xrf_math::glam::{Mat4, Vec3};
use xrf_engine_target::XrayEngine;
use xray_particles::ParticlesFile;
use xrf_particles::{ParticleEngineProfile, ParticleLibrary, ParticleObject, ParticleUpdateContext};

fn main() -> xrf_error::XrfResult {
  let library = ParticleLibrary::from(ParticlesFile::read_from_path(&"gamedata/particles.xr")?);
  let profile = ParticleEngineProfile::new(XrayEngine::Vanilla, ParticleEngineProfile::DEFAULT_UPDATE_COEFFICIENT);
  let context = ParticleUpdateContext {
    library: &library,
    profile: &profile,
    collider: None,
  };

  if let Some(instance) = library.create("explosions\\explosion_01", 1) {
    let mut object = ParticleObject::new(instance);

    object.update_parent(&Mat4::IDENTITY, Vec3::ZERO);
    object.play(0, &context);
    object.advance(100, Vec3::ZERO, true, &context);

    for effect in object.get_instance().get_effects() {
      println!("{}: {} live particles", effect.get_definition().name, effect.get_pool().len());
    }
  }

  Ok(())
}
```

## Simulation

`ParticleLibrary::create(name, seed)` returns a stopped `ParticleInstance` of the effect with that exact, case-sensitive
name, or else of the group. The seed starts its random sequence, so a run is repeatable.

- `play` starts it. `stop(true)` silences the sources and lets live particles finish; `stop(false)` clears them.
- `update_parent` places it in world space and passes the parent's velocity to its sources.
- `update(frame_milliseconds, context)` takes whole engine steps, at most three per update (99 ms at the default rate),
  and carries the remainder. An effect with a time limit stops itself, deferred, when it runs out.
- A group plays each enabled effect from its `time_0` to its `time_1`. Its own limit is `ParticleGroup::get_time_limit`;
  zero or less loops.

`ParticleObject` wraps an instance like the engine's `CParticlesObject`: `advance` updates it every frame while in view,
and otherwise on a schedule from every 30 ms near the view to every 525 ms at 200 m and beyond.

`ParticleUpdateContext` carries the library, the engine profile and an optional `ParticleCollider`, which finds the
nearest surface along a ray. Without a collider nothing collides. A collider is `Send + Sync`, since effects may step on
several threads.

## Drawing

`ParticleEffectInstance::get_sprite` tells how an effect's particles are drawn: the direction a sprite is turned to
(`ParticleAlignment`), how much its speed stretches it, and the frames of its texture (`ParticleTextureSheet`). The
particles themselves are in `get_pool`, in engine space.

## Engine differences

`ParticleEngineProfile` names the engine ([xrf-engine-target](../xrf-engine-target/README.md)) and its update
coefficient. The vanilla engine steps every 33 ms and ignores the coefficient. The extended engine scales the step by
`particle_update_mod`, clamped to its console range of 0.04 to 10, and truncates it to whole milliseconds.

```rust
use xrf_engine_target::XrayEngine;
use xrf_particles::ParticleEngineProfile;

let vanilla = ParticleEngineProfile::new(XrayEngine::Vanilla, 2.0);
let extended = ParticleEngineProfile::new(XrayEngine::Extended, 0.5);

assert_eq!(vanilla.get_step_milliseconds(), 33);
assert_eq!(extended.get_step_milliseconds(), 16);
assert_eq!(ParticleEngineProfile::new(XrayEngine::Extended, 0.0).get_update_coefficient(), 0.04);
```

## Checks

Run `cargo test --locked -p xrf-particles` from the repository root.
