pub mod audio;
pub mod obstacles;
pub mod player;
pub mod state;
pub mod textures;
pub mod ui;
pub mod world;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use crate::audio::TerraAudioPlugin;
use crate::obstacles::ObstaclesPlugin;
use crate::player::PlayerPlugin;
use crate::state::{GameState, RunData, FIXED_HZ};
use crate::ui::TerraUiPlugin;
use crate::world::WorldPlugin;

pub fn build_app() -> App {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Terra Shift v22.0 — Bevy PBR + WASM".to_string(),
            resolution: WindowResolution::new(1280.0, 720.0),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            ..default()
        }),
        ..default()
    }))
    .insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
    .init_resource::<RunData>()
    .init_state::<GameState>()
    .add_plugins((
        TerraAudioPlugin,
        WorldPlugin,
        PlayerPlugin,
        ObstaclesPlugin,
        TerraUiPlugin,
    ));
    app
}

#[cfg(test)]
mod tests {
    use crate::audio::synthesize_wav;
    use crate::state::{
        Biome, BufferedAction, PowerUpKind, RunData, BIOME_SEGMENT_LENGTH, CHRONOS_SPEED_FACTOR,
        JETPACK_ALTITUDE, JETPACK_DURATION, JETPACK_LANDING_INVULN, RIFT_APPROACH_METERS,
    };

    #[test]
    fn right_lane_projects_to_the_right_of_center() {
        use bevy::math::{Mat4, Vec3};
        use crate::state::lane_to_x;
        let view = Mat4::look_at_rh(Vec3::new(0.0, 4.4, -7.8), Vec3::new(0.0, 1.4, 20.0), Vec3::Y);
        let screen_x = |lane| view.transform_point3(Vec3::new(lane_to_x(lane), 0.0, 0.0)).x;
        assert!(screen_x(-1) < screen_x(0) && screen_x(0) < screen_x(1));
    }

    #[test]
    fn fixed_step_determinism_identical_seeds() {
        let mut a = RunData::new_seeded(20261217);
        let mut b = RunData::new_seeded(20261217);
        a.queue_action(BufferedAction::LaneRight);
        b.queue_action(BufferedAction::LaneRight);
        for _ in 0..240 {
            a.tick_kinematics(1.0 / 120.0);
            b.tick_kinematics(1.0 / 120.0);
        }
        assert!((a.distance - b.distance).abs() < 1e-5);
        assert!((a.score - b.score).abs() < 1e-4);
        assert_eq!(a.lane, b.lane);
    }

    #[test]
    fn pause_clears_input_buffer() {
        let mut run = RunData::new_seeded(42);
        run.queue_action(BufferedAction::Jump);
        assert!(run.buffered_action.is_some());
        run.clear_input_buffer();
        assert!(run.buffered_action.is_none());
    }

    #[test]
    fn jetpack_sky_run_and_landing_invuln() {
        let mut run = RunData::new_seeded(99);
        run.activate_powerup(PowerUpKind::Jetpack);
        assert!((run.jetpack_timer - JETPACK_DURATION).abs() < 1e-4);

        for _ in 0..180 {
            run.tick_kinematics(1.0 / 120.0);
        }
        assert!(run.y > JETPACK_ALTITUDE - 0.5);

        // Run past Jetpack duration
        for _ in 0..600 {
            run.tick_kinematics(1.0 / 120.0);
        }
        assert_eq!(run.jetpack_timer, 0.0);
        assert!(run.invuln_timer > 0.0 && run.invuln_timer <= JETPACK_LANDING_INVULN);
    }

    #[test]
    fn chronos_slows_speed_by_36_percent() {
        let mut run = RunData::new_seeded(7);
        let normal = run.current_speed();
        run.activate_powerup(PowerUpKind::Chronos);
        let slowed = run.current_speed();
        assert!((slowed / normal - CHRONOS_SPEED_FACTOR).abs() < 1e-4);
    }

    #[test]
    fn biome_cycling_and_rift_window() {
        assert_eq!(Biome::from_distance(0.0), Biome::Forest);
        assert_eq!(Biome::from_distance(BIOME_SEGMENT_LENGTH + 1.0), Biome::City);
        assert_eq!(
            Biome::from_distance(BIOME_SEGMENT_LENGTH * 2.0 + 1.0),
            Biome::Cyberpunk
        );
        assert!(Biome::is_rift_approach(
            BIOME_SEGMENT_LENGTH - RIFT_APPROACH_METERS + 1.0
        ));
        assert!(!Biome::is_rift_approach(100.0));
    }

    #[test]
    fn shield_and_hoverboard_absorb_hits() {
        let mut run = RunData::new_seeded(12);
        run.activate_powerup(PowerUpKind::Hoverboard);
        run.activate_powerup(PowerUpKind::Shield);
        assert!(!run.resolve_hit()); // hoverboard absorbs
        run.invuln_timer = 0.0;
        assert!(!run.resolve_hit()); // shield absorbs
        run.invuln_timer = 0.0;
        assert!(run.resolve_hit()); // now game over
    }

    #[test]
    fn wav_header_and_costume_economy() {
        let wav = synthesize_wav(440.0, 880.0, 0.1, 0.3, 0.0);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");

        let mut run = RunData::new_seeded(5);
        run.total_coins = 500;
        assert!(run.buy_or_equip_costume(4)); // Golge Ninja = 500
        assert_eq!(run.total_coins, 0);
        assert_eq!(run.selected_costume, 4);
    }
}
