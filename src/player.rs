use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::audio::{PlaySfx, SfxKind};
use crate::state::{BufferedAction, GameState, PowerUpKind, RunData, COSTUMES};

#[derive(Component)]
pub struct HeroRoot;

#[derive(Component)]
pub struct HeroTorso;

#[derive(Component)]
pub struct HeroHead;

#[derive(Component)]
pub struct HeroLeg {
    pub sign: f32,
}

#[derive(Component)]
pub struct HeroArm {
    pub sign: f32,
}

#[derive(Component)]
pub struct HeroHoverboard;

#[derive(Component)]
pub struct HeroJetpack;

#[derive(Component)]
pub struct HeroShield;

#[derive(Resource)]
pub struct HeroMaterials {
    pub jacket: Handle<StandardMaterial>,
    pub pants: Handle<StandardMaterial>,
    pub accent: Handle<StandardMaterial>,
    pub gear: Handle<StandardMaterial>,
    pub skin: Handle<StandardMaterial>,
}

#[derive(Resource, Default)]
pub struct TouchSwipeTracker {
    pub active_id: Option<u64>,
    pub start_pos: Vec2,
    pub triggered: bool,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchSwipeTracker>()
            .add_systems(Startup, spawn_hero)
            .add_systems(OnEnter(GameState::Paused), clear_buffer_on_pause)
            .add_systems(
                Update,
                (
                    handle_input,
                    sync_costume_materials,
                    animate_hero,
                    tick_non_playing_time,
                ),
            )
            .add_systems(FixedUpdate, fixed_step_player.run_if(in_state(GameState::Playing)));
    }
}

fn spawn_hero(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let c = COSTUMES[0];
    let mats = HeroMaterials {
        jacket: materials.add(StandardMaterial {
            base_color: c.jacket,
            metallic: c.metallic,
            perceptual_roughness: 0.42,
            ..default()
        }),
        pants: materials.add(StandardMaterial {
            base_color: c.pants,
            perceptual_roughness: 0.72,
            ..default()
        }),
        accent: materials.add(StandardMaterial {
            base_color: c.accent,
            emissive: c.accent_emissive,
            metallic: 0.35,
            perceptual_roughness: 0.32,
            ..default()
        }),
        gear: materials.add(StandardMaterial {
            base_color: c.gear,
            metallic: 0.5,
            perceptual_roughness: 0.38,
            ..default()
        }),
        skin: materials.add(StandardMaterial {
            base_color: c.skin,
            perceptual_roughness: 0.68,
            ..default()
        }),
    };

    let hover_mat = materials.add(StandardMaterial {
        base_color: PowerUpKind::Hoverboard.color(),
        emissive: PowerUpKind::Hoverboard.emissive(),
        metallic: 0.7,
        perceptual_roughness: 0.2,
        ..default()
    });
    let jetpack_mat = materials.add(StandardMaterial {
        base_color: PowerUpKind::Jetpack.color(),
        emissive: PowerUpKind::Jetpack.emissive(),
        metallic: 0.75,
        perceptual_roughness: 0.25,
        ..default()
    });
    let plasma_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.2, 0.95, 1.0, 0.85),
        emissive: LinearRgba::new(0.4, 3.4, 4.2, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let shield_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.18, 0.88, 1.0, 0.22),
        emissive: LinearRgba::new(0.25, 1.8, 2.6, 1.0),
        alpha_mode: AlphaMode::Blend,
        metallic: 0.2,
        perceptual_roughness: 0.1,
        ..default()
    });

    commands
        .spawn((
            HeroRoot,
            Transform::from_xyz(0.0, 0.0, 0.0),
            Visibility::Visible,
        ))
        .with_children(|hero| {
            // Torso (Jacket) + Emissive Scarf/Belt
            hero.spawn((
                HeroTorso,
                Mesh3d(meshes.add(Cuboid::new(0.76, 0.86, 0.42))),
                MeshMaterial3d(mats.jacket.clone()),
                Transform::from_xyz(0.0, 1.18, 0.0),
            ))
            .with_children(|t| {
                t.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.84, 0.16, 0.48))),
                    MeshMaterial3d(mats.accent.clone()),
                    Transform::from_xyz(0.0, 0.34, 0.0),
                ));
                t.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.80, 0.12, 0.45))),
                    MeshMaterial3d(mats.gear.clone()),
                    Transform::from_xyz(0.0, -0.34, 0.0),
                ));
            });

            // Head + Hair/Visor
            hero.spawn((
                HeroHead,
                Mesh3d(meshes.add(Sphere::new(0.30))),
                MeshMaterial3d(mats.skin.clone()),
                Transform::from_xyz(0.0, 1.88, 0.0),
            ))
            .with_children(|h| {
                h.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.56, 0.34, 0.42))),
                    MeshMaterial3d(mats.gear.clone()),
                    Transform::from_xyz(0.0, 0.12, -0.10),
                ));
                h.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.52, 0.12, 0.14))),
                    MeshMaterial3d(mats.accent.clone()),
                    Transform::from_xyz(0.0, 0.02, 0.26),
                ));
            });

            // Left & Right Legs
            for sign in [-1.0_f32, 1.0] {
                hero.spawn((
                    HeroLeg { sign },
                    Mesh3d(meshes.add(Capsule3d::new(0.14, 0.62))),
                    MeshMaterial3d(mats.pants.clone()),
                    Transform::from_xyz(sign * 0.22, 0.46, 0.0),
                ));
            }

            // Left & Right Arms
            for sign in [-1.0_f32, 1.0] {
                hero.spawn((
                    HeroArm { sign },
                    Mesh3d(meshes.add(Capsule3d::new(0.11, 0.56))),
                    MeshMaterial3d(mats.jacket.clone()),
                    Transform::from_xyz(sign * 0.52, 1.18, 0.0),
                ));
            }

            // Neon Hoverboard
            hero.spawn((
                HeroHoverboard,
                Mesh3d(meshes.add(Cuboid::new(0.96, 0.14, 2.25))),
                MeshMaterial3d(hover_mat),
                Transform::from_xyz(0.0, 0.08, 0.0),
                Visibility::Hidden,
            ));

            // Dual-Thruster Jetpack + Plasma Cones
            hero.spawn((
                HeroJetpack,
                Transform::from_xyz(0.0, 1.18, -0.34),
                Visibility::Hidden,
            ))
            .with_children(|jp| {
                for sign in [-1.0_f32, 1.0] {
                    jp.spawn((
                        Mesh3d(meshes.add(Cylinder::new(0.14, 0.68))),
                        MeshMaterial3d(jetpack_mat.clone()),
                        Transform::from_xyz(sign * 0.24, 0.0, 0.0),
                    ));
                    jp.spawn((
                        Mesh3d(meshes.add(Cone::new(0.15, 0.72))),
                        MeshMaterial3d(plasma_mat.clone()),
                        Transform::from_xyz(sign * 0.24, -0.66, 0.0)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
                    ));
                }
            });

            // Glowing Shield Sphere
            hero.spawn((
                HeroShield,
                Mesh3d(meshes.add(Sphere::new(1.38))),
                MeshMaterial3d(shield_mat),
                Transform::from_xyz(0.0, 1.12, 0.0),
                Visibility::Hidden,
            ));
        });

    commands.insert_resource(mats);
}

fn clear_buffer_on_pause(mut run: ResMut<RunData>) {
    run.clear_input_buffer();
}

fn tick_non_playing_time(
    time: Res<Time>,
    state: Res<State<GameState>>,
    mut run: ResMut<RunData>,
) {
    if *state.get() != GameState::Playing {
        run.time += time.delta_secs();
    }
}

fn fixed_step_player(time: Res<Time<Fixed>>, mut run: ResMut<RunData>) {
    run.tick_kinematics(time.delta_secs());
}

fn handle_input(
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut run: ResMut<RunData>,
    mut swipe: ResMut<TouchSwipeTracker>,
    mut sfx: EventWriter<PlaySfx>,
) {
    if keys.just_pressed(KeyCode::KeyM) {
        run.muted = !run.muted;
    }

    match *state.get() {
        GameState::Menu => {
            if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter) {
                run.reset_run(20261217);
                next_state.set(GameState::Playing);
            } else if keys.just_pressed(KeyCode::KeyG) {
                run.garage_preview = run.selected_costume;
                run.costume_dirty = true;
                next_state.set(GameState::Garage);
            }
        }
        GameState::Garage => {
            if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
                run.garage_preview = (run.garage_preview + COSTUMES.len() - 1) % COSTUMES.len();
                run.costume_dirty = true;
                sfx.send(PlaySfx(SfxKind::Lane));
            } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
                run.garage_preview = (run.garage_preview + 1) % COSTUMES.len();
                run.costume_dirty = true;
                sfx.send(PlaySfx(SfxKind::Lane));
            } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
                let idx = run.garage_preview;
                if run.buy_or_equip_costume(idx) {
                    sfx.send(PlaySfx(SfxKind::PowerUp));
                }
            } else if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyG) {
                run.costume_dirty = true;
                next_state.set(GameState::Menu);
            }
        }
        GameState::Paused => {
            if keys.just_pressed(KeyCode::KeyP)
                || keys.just_pressed(KeyCode::Escape)
                || keys.just_pressed(KeyCode::Space)
            {
                next_state.set(GameState::Playing);
            } else if keys.just_pressed(KeyCode::KeyR) {
                run.reset_run(20261217);
                next_state.set(GameState::Playing);
            }
        }
        GameState::GameOver => {
            if keys.just_pressed(KeyCode::Space)
                || keys.just_pressed(KeyCode::Enter)
                || keys.just_pressed(KeyCode::KeyR)
            {
                run.reset_run(20261217);
                next_state.set(GameState::Playing);
            } else if keys.just_pressed(KeyCode::KeyG) {
                run.garage_preview = run.selected_costume;
                run.costume_dirty = true;
                next_state.set(GameState::Garage);
            }
        }
        GameState::Playing => {
            if keys.just_pressed(KeyCode::KeyP) || keys.just_pressed(KeyCode::Escape) {
                next_state.set(GameState::Paused);
                return;
            }
            if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
                run.queue_action(BufferedAction::LaneLeft);
                sfx.send(PlaySfx(SfxKind::Lane));
            } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
                run.queue_action(BufferedAction::LaneRight);
                sfx.send(PlaySfx(SfxKind::Lane));
            } else if keys.just_pressed(KeyCode::ArrowUp)
                || keys.just_pressed(KeyCode::KeyW)
                || keys.just_pressed(KeyCode::Space)
            {
                run.queue_action(BufferedAction::Jump);
                sfx.send(PlaySfx(SfxKind::Jump));
            } else if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS) {
                run.queue_action(BufferedAction::Slide);
                sfx.send(PlaySfx(SfxKind::Slide));
            }

            // Mobile Touch Swipe (4% short-edge threshold)
            let short_edge = window_q
                .get_single()
                .map(|w| w.width().min(w.height()))
                .unwrap_or(400.0);
            let thresh = (short_edge * 0.04).max(16.0);

            for t in touches.iter_just_pressed() {
                swipe.active_id = Some(t.id());
                swipe.start_pos = t.position();
                swipe.triggered = false;
            }
            if let Some(id) = swipe.active_id {
                if let Some(t) = touches.get_pressed(id) {
                    if !swipe.triggered {
                        let d = t.position() - swipe.start_pos;
                        if d.length() >= thresh {
                            swipe.triggered = true;
                            if d.x.abs() > d.y.abs() {
                                if d.x < 0.0 {
                                    run.queue_action(BufferedAction::LaneLeft);
                                } else {
                                    run.queue_action(BufferedAction::LaneRight);
                                }
                                sfx.send(PlaySfx(SfxKind::Lane));
                            } else if d.y < 0.0 {
                                run.queue_action(BufferedAction::Jump);
                                sfx.send(PlaySfx(SfxKind::Jump));
                            } else {
                                run.queue_action(BufferedAction::Slide);
                                sfx.send(PlaySfx(SfxKind::Slide));
                            }
                        }
                    }
                } else {
                    swipe.active_id = None;
                    swipe.triggered = false;
                }
            }
        }
    }
}

fn sync_costume_materials(
    mut run: ResMut<RunData>,
    state: Res<State<GameState>>,
    hero_mats: Res<HeroMaterials>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !run.costume_dirty {
        return;
    }
    run.costume_dirty = false;
    let idx = if *state.get() == GameState::Garage {
        run.garage_preview
    } else {
        run.selected_costume
    };
    let c = COSTUMES[idx];

    if let Some(m) = materials.get_mut(&hero_mats.jacket) {
        m.base_color = c.jacket;
        m.metallic = c.metallic;
    }
    if let Some(m) = materials.get_mut(&hero_mats.pants) {
        m.base_color = c.pants;
    }
    if let Some(m) = materials.get_mut(&hero_mats.accent) {
        m.base_color = c.accent;
        m.emissive = c.accent_emissive;
    }
    if let Some(m) = materials.get_mut(&hero_mats.gear) {
        m.base_color = c.gear;
    }
    if let Some(m) = materials.get_mut(&hero_mats.skin) {
        m.base_color = c.skin;
    }
}

fn animate_hero(
    run: Res<RunData>,
    state: Res<State<GameState>>,
    mut root_q: Query<(&mut Transform, &mut Visibility), With<HeroRoot>>,
    mut torso_q: Query<&mut Transform, (With<HeroTorso>, Without<HeroRoot>)>,
    mut head_q: Query<&mut Transform, (With<HeroHead>, Without<HeroRoot>, Without<HeroTorso>)>,
    mut leg_q: Query<
        (&HeroLeg, &mut Transform),
        (Without<HeroRoot>, Without<HeroTorso>, Without<HeroHead>),
    >,
    mut arm_q: Query<
        (&HeroArm, &mut Transform),
        (
            Without<HeroRoot>,
            Without<HeroTorso>,
            Without<HeroHead>,
            Without<HeroLeg>,
        ),
    >,
    mut hover_q: Query<&mut Visibility, (With<HeroHoverboard>, Without<HeroRoot>)>,
    mut jet_q: Query<
        &mut Visibility,
        (With<HeroJetpack>, Without<HeroRoot>, Without<HeroHoverboard>),
    >,
    mut shield_q: Query<
        &mut Visibility,
        (
            With<HeroShield>,
            Without<HeroRoot>,
            Without<HeroHoverboard>,
            Without<HeroJetpack>,
        ),
    >,
) {
    let is_garage = *state.get() == GameState::Garage;
    let is_playing = *state.get() == GameState::Playing;
    let sliding = run.slide_timer > 0.0 && is_playing;

    if let Ok((mut tf, mut vis)) = root_q.get_single_mut() {
        tf.translation = if is_garage {
            Vec3::ZERO
        } else {
            Vec3::new(run.x, run.y, 0.0)
        };
        tf.rotation = if is_garage {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_z(run.lean)
        };
        let blink_hide =
            is_playing && run.invuln_timer > 0.0 && ((run.time * 22.0) as i32 % 2 == 0);
        *vis = if blink_hide {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }

    if let Ok(mut torso) = torso_q.get_single_mut() {
        torso.translation.y = if sliding { 0.62 } else { 1.18 };
        torso.rotation = if sliding {
            Quat::from_rotation_x(-1.05)
        } else if run.jetpack_timer > 0.0 && is_playing {
            Quat::from_rotation_x(0.32)
        } else {
            Quat::from_rotation_x(0.08)
        };
    }

    if let Ok(mut head) = head_q.get_single_mut() {
        head.translation.y = if sliding { 1.05 } else { 1.88 };
    }

    let swing = if !is_playing || run.jetpack_timer > 0.0 || run.hoverboard_timer > 0.0 || sliding {
        0.0
    } else {
        run.run_cycle.sin() * 0.72
    };

    for (leg, mut tf) in &mut leg_q {
        tf.rotation = Quat::from_rotation_x(leg.sign * swing);
        tf.translation.y = if sliding { 0.25 } else { 0.46 };
    }

    for (arm, mut tf) in &mut arm_q {
        tf.rotation = Quat::from_rotation_x(-arm.sign * swing * 0.85);
        tf.translation.y = if sliding { 0.72 } else { 1.18 };
    }

    if let Ok(mut v) = hover_q.get_single_mut() {
        *v = if is_playing && run.hoverboard_timer > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut v) = jet_q.get_single_mut() {
        *v = if is_playing && run.jetpack_timer > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut v) = shield_q.get_single_mut() {
        *v = if is_playing && run.shield_active {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
