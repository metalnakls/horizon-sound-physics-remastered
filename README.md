# Sound Physics Remastered (Horizon Rust port)

A Rust port of [Sound Physics Remastered](https://github.com/henkelmax/Sound-Physics-Remastered) (henkelmax, GPL-3.0-only) for the Horizon client. Port repo: `Sparticle62ops/horizon-sound-physics-remastered`; master copy in `horizon-modport/ports/sound-physics-remastered`.

## Local integration

The port attenuates block, creature and player sounds when the client receives
a level sound request. It samples intervening materials up to 128 blocks away.
Music, interface sounds, weather and the player's own entity sounds bypass it.
Horizon continues to apply distance falloff and pitch.

The reverb estimator runs only in tests. No reverb or low-pass audio filter is
applied. Moving sounds use their initial occlusion until playback ends.
See the [system guide](SYSTEM.md) for the call path and checks.

## Licence
Upstream Sound Physics Remastered is GPL-3.0-only, Copyright (c) henkelmax. This port carries the upstream license and credit (see LICENSE).
