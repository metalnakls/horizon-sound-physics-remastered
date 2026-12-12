//! Sound Physics Remastered for Horizon. Client level sound requests use
//! the material raymarcher before Horizon applies its own distance curve.
pub mod runtime;

use mod_api::{
    BlockMetadata, ClientHost, Flow, Hooks, HostBlockStates, HostSide, LevelRef,
    PlayLevelSoundAtEntityEvent, PlayLevelSoundAtPositionEvent, SoundSource,
};
use runtime::occlusion::{VoxelWorld, direct_occlusion};

struct Scene<'a> {
    host: &'a dyn ClientHost,
    level: LevelRef,
}

impl VoxelWorld for Scene<'_> {
    fn block_at(&self, x: i32, y: i32, z: i32) -> f32 {
        let Some(state) = self.level.block_state(self.host, [x, y, z]) else {
            return 0.0;
        };
        let facts = self.host.block_states();
        let Ok(name) = facts.name(state.block()) else { return 0.0 };
        runtime::materials::absorption(name, facts.is_solid_render(state).unwrap_or(false))
    }
}

fn attenuate(
    host: &dyn ClientHost,
    level: LevelRef,
    position: [f64; 3],
    source: SoundSource,
    volume: &mut f32,
) {
    if *volume <= 0.0 || !matches!(source,
        SoundSource::Blocks | SoundSource::Hostile | SoundSource::Neutral | SoundSource::Players
    ) {
        return;
    }
    let strength = host.setting_f64("attenuation").unwrap_or(100.) as f32 / 100.;
    if strength == 0. { return; }
    let Some(player) = host.local_player() else { return };
    if player.level(host) != Some(level) {
        return;
    }
    let Some(eye) = player.entity().eye_position(host) else { return };
    let scene = Scene { host, level };
    let loss = direct_occlusion(&scene, eye.into(), position.into());
    *volume *= 1.0 - loss * strength;
}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.register_setting(mod_api::SettingSpec::range("attenuation", "sound_physics_remastered.setting.attenuation", 0.0, 100.0, 1.0, 100.0)).expect("attenuation");
    }

    fn play_level_sound_at_position(
        &self,
        host: HostSide<'_>,
        event: &mut PlayLevelSoundAtPositionEvent<'_>,
    ) -> Flow {
        if let HostSide::Client(host) = host {
            attenuate(host, event.level, event.position, *event.source, &mut event.volume);
        }
        Flow::Continue
    }

    fn play_level_sound_at_entity(
        &self,
        host: HostSide<'_>,
        event: &mut PlayLevelSoundAtEntityEvent<'_>,
    ) -> Flow {
        if let HostSide::Client(host) = host
            && host.local_player().is_some_and(|p| p.entity() != event.entity)
            && let Some(level) = event.entity.level(host)
            && let Some(position) = event.entity.position(host)
        {
            attenuate(host, level, position, *event.source, &mut event.volume);
        }
        Flow::Continue
    }
}
