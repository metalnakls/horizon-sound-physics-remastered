# Sound occlusion

Horizon sends positional and entity level sound requests to the two hooks
in `src/lib.rs`. Only the client reads the level and local eye position.
`Scene` supplies live block states to the material model and the direct ray
in `src/runtime.rs`. The output scales the event's current volume before
the platform audio backend handles distance and playback. Unsupported
categories and unloaded cells add no attenuation.

Run `cargo test --lib --locked` with the pinned SDK at `.horizon/sdk/api`.
For a client check, compare a stationary creature across a clear path,
glass, stone and wool at the same distance. Check music and local player
sounds independently. The upstream reverb model has no backend effect.

## In-game settings

The attenuation slider scales the computed material loss for both sound paths. At zero the direct ray is skipped. Compare the same source behind a wall after restart.
