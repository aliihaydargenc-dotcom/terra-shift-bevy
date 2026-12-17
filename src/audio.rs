use std::f32::consts::PI;
use std::sync::Arc;

use bevy::prelude::*;

use crate::state::RunData;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SfxKind {
    Lane,
    Jump,
    Slide,
    Coin,
    PowerUp,
    Jetpack,
    Dodge,
    Hit,
}

#[derive(Event, Debug, Clone, Copy)]
pub struct PlaySfx(pub SfxKind);

#[derive(Resource)]
pub struct SoundBank {
    pub lane: Handle<AudioSource>,
    pub jump: Handle<AudioSource>,
    pub slide: Handle<AudioSource>,
    pub coin: Handle<AudioSource>,
    pub powerup: Handle<AudioSource>,
    pub jetpack: Handle<AudioSource>,
    pub dodge: Handle<AudioSource>,
    pub hit: Handle<AudioSource>,
}

pub struct TerraAudioPlugin;

impl Plugin for TerraAudioPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<PlaySfx>()
            .add_systems(Startup, setup_sound_bank)
            .add_systems(Update, handle_play_sfx);
    }
}

fn setup_sound_bank(mut commands: Commands, mut audio_assets: ResMut<Assets<AudioSource>>) {
    let mut make = |f0: f32, f1: f32, dur: f32, gain: f32, noise: f32| {
        let wav = synthesize_wav(f0, f1, dur, gain, noise);
        audio_assets.add(AudioSource {
            bytes: Arc::from(wav),
        })
    };

    commands.insert_resource(SoundBank {
        lane: make(420.0, 620.0, 0.06, 0.28, 0.0),
        jump: make(240.0, 680.0, 0.13, 0.34, 0.0),
        slide: make(320.0, 120.0, 0.14, 0.30, 0.18),
        coin: make(880.0, 1320.0, 0.09, 0.32, 0.0),
        powerup: make(440.0, 1180.0, 0.24, 0.38, 0.0),
        jetpack: make(180.0, 520.0, 0.32, 0.36, 0.30),
        dodge: make(660.0, 990.0, 0.08, 0.26, 0.0),
        hit: make(160.0, 55.0, 0.24, 0.45, 0.35),
    });
}

fn handle_play_sfx(
    mut commands: Commands,
    mut events: EventReader<PlaySfx>,
    bank: Option<Res<SoundBank>>,
    run: Res<RunData>,
) {
    let Some(bank) = bank else { return };
    if run.muted {
        events.clear();
        return;
    }
    for ev in events.read() {
        let handle = match ev.0 {
            SfxKind::Lane => bank.lane.clone(),
            SfxKind::Jump => bank.jump.clone(),
            SfxKind::Slide => bank.slide.clone(),
            SfxKind::Coin => bank.coin.clone(),
            SfxKind::PowerUp => bank.powerup.clone(),
            SfxKind::Jetpack => bank.jetpack.clone(),
            SfxKind::Dodge => bank.dodge.clone(),
            SfxKind::Hit => bank.hit.clone(),
        };
        commands.spawn((AudioPlayer::new(handle), PlaybackSettings::DESPAWN));
    }
}

/// Pure-Rust 16-bit mono PCM WAV synthesizer (zero external audio files needed).
pub fn synthesize_wav(f0: f32, f1: f32, duration_s: f32, gain: f32, noise_mix: f32) -> Vec<u8> {
    let sample_rate: u32 = 22_050;
    let num_samples = (sample_rate as f32 * duration_s).max(1.0) as usize;
    let data_bytes = (num_samples * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_bytes as usize);

    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // Mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    let mut phase = 0.0_f32;
    let mut lcg: u32 = 0x1234_5678;
    for i in 0..num_samples {
        let t = i as f32 / num_samples as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += 2.0 * PI * freq / sample_rate as f32;
        let env = (1.0 - t).powf(1.5) * (t * 25.0).min(1.0);
        lcg = lcg.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = ((lcg >> 16) as f32 / 32768.0) - 1.0;
        let sig = (phase.sin() * (1.0 - noise_mix) + white * noise_mix) * env * gain;
        let s16 = (sig.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&s16.to_le_bytes());
    }
    out
}
