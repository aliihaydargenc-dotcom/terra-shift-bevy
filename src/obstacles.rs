use bevy::prelude::*;

use crate::audio::{PlaySfx, SfxKind};
use crate::state::{
    lane_to_x, GameState, ObstacleKind, PowerUpKind, RunData, JETPACK_ALTITUDE, LANE_WIDTH,
};

#[derive(Component)]
pub struct ObstacleEntity {
    pub kind: ObstacleKind,
    pub lane: i8,
    pub half_len: f32,
    pub dodged: bool,
}

#[derive(Component)]
pub struct CoinEntity {
    pub lane: i8,
    pub is_sky: bool,
}

#[derive(Component)]
pub struct PowerUpEntity {
    pub kind: PowerUpKind,
    pub lane: i8,
}

#[derive(Component)]
pub struct ParticleEntity {
    pub vel: Vec3,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Resource)]
pub struct EntityAssets {
    pub coin_mesh: Handle<Mesh>,
    pub coin_mat: Handle<StandardMaterial>,
    pub powerup_mesh: Handle<Mesh>,
    pub particle_mesh: Handle<Mesh>,
    pub strip_mesh: Handle<Mesh>,
    pub blocker_mesh: Handle<Mesh>,
    pub jump_mesh: Handle<Mesh>,
    pub slide_beam_mesh: Handle<Mesh>,
    pub slide_pillar_mesh: Handle<Mesh>,
    pub oncoming_mesh: Handle<Mesh>,
    pub body_dark_mat: Handle<StandardMaterial>,
    pub telegraph_blocker: Handle<StandardMaterial>,
    pub telegraph_jump: Handle<StandardMaterial>,
    pub telegraph_slide: Handle<StandardMaterial>,
    pub telegraph_oncoming: Handle<StandardMaterial>,
}

pub struct ObstaclesPlugin;

impl Plugin for ObstaclesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_entity_assets)
            .add_systems(OnEnter(GameState::Playing), clear_entities_on_fresh_run)
            .add_systems(
                Update,
                (
                    spawn_wave_system,
                    update_obstacles_and_collisions,
                    update_coins_and_powerups,
                    update_particles,
                )
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

fn setup_entity_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let make_tele = |mats: &mut Assets<StandardMaterial>, k: ObstacleKind| {
        mats.add(StandardMaterial {
            base_color: k.telegraph_color(),
            emissive: k.telegraph_emissive(),
            perceptual_roughness: 0.25,
            ..default()
        })
    };

    let telegraph_blocker = make_tele(&mut materials, ObstacleKind::Blocker);
    let telegraph_jump = make_tele(&mut materials, ObstacleKind::Jump);
    let telegraph_slide = make_tele(&mut materials, ObstacleKind::Slide);
    let telegraph_oncoming = make_tele(&mut materials, ObstacleKind::Oncoming);

    let assets = EntityAssets {
        coin_mesh: meshes.add(Cylinder::new(0.40, 0.16)),
        coin_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.16),
            emissive: LinearRgba::new(1.8, 1.35, 0.15, 1.0),
            metallic: 0.92,
            perceptual_roughness: 0.16,
            ..default()
        }),
        powerup_mesh: meshes.add(Sphere::new(0.55)),
        particle_mesh: meshes.add(Cuboid::new(0.22, 0.22, 0.22)),
        strip_mesh: meshes.add(Cuboid::new(LANE_WIDTH * 0.82, 0.06, 4.2)),
        blocker_mesh: meshes.add(Cuboid::new(2.15, 2.5, 2.2)),
        jump_mesh: meshes.add(Cuboid::new(2.25, 1.05, 0.95)),
        slide_beam_mesh: meshes.add(Cuboid::new(2.4, 1.25, 0.95)),
        slide_pillar_mesh: meshes.add(Cuboid::new(0.26, 2.75, 0.45)),
        oncoming_mesh: meshes.add(Cuboid::new(2.05, 1.65, 3.6)),
        body_dark_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.18, 0.25),
            metallic: 0.45,
            perceptual_roughness: 0.48,
            ..default()
        }),
        telegraph_blocker,
        telegraph_jump,
        telegraph_slide,
        telegraph_oncoming,
    };
    commands.insert_resource(assets);
}

fn clear_entities_on_fresh_run(
    mut commands: Commands,
    run: Res<RunData>,
    obs_q: Query<Entity, With<ObstacleEntity>>,
    coin_q: Query<Entity, With<CoinEntity>>,
    pu_q: Query<Entity, With<PowerUpEntity>>,
    part_q: Query<Entity, With<ParticleEntity>>,
) {
    // Only wipe entities if starting a fresh run (distance == 0), not when resuming from Pause
    if run.distance > 0.1 {
        return;
    }
    for e in obs_q
        .iter()
        .chain(coin_q.iter())
        .chain(pu_q.iter())
        .chain(part_q.iter())
    {
        commands.entity(e).despawn_recursive();
    }
}

fn spawn_wave_system(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<RunData>,
    assets: Res<EntityAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Jetpack sky coin lines + plasma exhaust particles
    if run.jetpack_timer > 0.0 {
        run.sky_coin_timer -= time.delta_secs();
        if run.sky_coin_timer <= 0.0 {
            run.sky_coin_timer = 0.24;
            if run.rng.next_f32() < 0.22 {
                run.sky_coin_lane = (run.rng.range_usize(3) as i8) - 1;
            }
            let x = lane_to_x(run.sky_coin_lane);
            commands.spawn((
                CoinEntity {
                    lane: run.sky_coin_lane,
                    is_sky: true,
                },
                Mesh3d(assets.coin_mesh.clone()),
                MeshMaterial3d(assets.coin_mat.clone()),
                Transform::from_xyz(x, JETPACK_ALTITUDE + 0.85, 62.0)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            ));
        }

        // Dual plasma exhaust particles
        let plasma_col = if (run.time * 24.0) as i32 % 2 == 0 {
            LinearRgba::new(3.8, 1.4, 0.2, 1.0)
        } else {
            LinearRgba::new(0.2, 3.2, 4.0, 1.0)
        };
        let pmat = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: plasma_col,
            unlit: true,
            ..default()
        });
        for sign in [-0.25_f32, 0.25] {
            commands.spawn((
                ParticleEntity {
                    vel: Vec3::new(sign * 0.6, -4.5, -14.0),
                    life: 0.22,
                    max_life: 0.22,
                },
                Mesh3d(assets.particle_mesh.clone()),
                MeshMaterial3d(pmat.clone()),
                Transform::from_xyz(run.x + sign, run.y + 0.5, -0.4),
            ));
        }
    }

    if run.distance < run.next_spawn_dist {
        return;
    }
    let gap = (22.0 - run.distance * 0.004).clamp(13.5, 22.0);
    run.next_spawn_dist = run.distance + gap;

    let spawn_z = 92.0;
    let lane = (run.rng.range_usize(3) as i8) - 1;
    let roll = run.rng.next_f32();
    let kind = if roll < 0.34 {
        ObstacleKind::Blocker
    } else if roll < 0.60 {
        ObstacleKind::Jump
    } else if roll < 0.82 {
        ObstacleKind::Slide
    } else {
        ObstacleKind::Oncoming
    };

    spawn_obstacle(&mut commands, &assets, lane, kind, spawn_z);

    // Occasional second obstacle in another lane (never blocking all 3 lanes)
    if run.distance > 120.0 && run.rng.next_f32() < 0.32 {
        let other = match lane {
            -1 => 1,
            1 => -1,
            _ => {
                if run.rng.next_f32() < 0.5 {
                    -1
                } else {
                    1
                }
            }
        };
        let second_kind = if run.rng.next_f32() < 0.5 {
            ObstacleKind::Jump
        } else {
            ObstacleKind::Slide
        };
        spawn_obstacle(&mut commands, &assets, other, second_kind, spawn_z + 2.5);
    }

    // Spawn 5-coin arc in a safe lane
    let coin_lane = match lane {
        -1 => 0,
        0 => 1,
        _ => 0,
    };
    let cx = lane_to_x(coin_lane);
    for i in 0..5 {
        commands.spawn((
            CoinEntity {
                lane: coin_lane,
                is_sky: false,
            },
            Mesh3d(assets.coin_mesh.clone()),
            MeshMaterial3d(assets.coin_mat.clone()),
            Transform::from_xyz(cx, 1.05, spawn_z + i as f32 * 2.4 - 4.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
        ));
    }

    // Power-up spawn (~22% chance per wave)
    if run.rng.next_f32() < 0.22 {
        let pu_kind = match run.rng.range_usize(6) {
            0 => PowerUpKind::Shield,
            1 => PowerUpKind::Magnet,
            2 => PowerUpKind::DoubleScore,
            3 => PowerUpKind::Hoverboard,
            4 => PowerUpKind::Chronos,
            _ => PowerUpKind::Jetpack,
        };
        let pu_mat = materials.add(StandardMaterial {
            base_color: pu_kind.color(),
            emissive: pu_kind.emissive(),
            metallic: 0.4,
            perceptual_roughness: 0.15,
            ..default()
        });
        commands.spawn((
            PowerUpEntity {
                kind: pu_kind,
                lane: coin_lane,
            },
            Mesh3d(assets.powerup_mesh.clone()),
            MeshMaterial3d(pu_mat),
            Transform::from_xyz(cx, 1.35, spawn_z + 8.0),
        ));
    }
}

fn spawn_obstacle(
    commands: &mut Commands,
    assets: &EntityAssets,
    lane: i8,
    kind: ObstacleKind,
    z: f32,
) {
    let x = lane_to_x(lane);
    let (half_len, tele_mat) = match kind {
        ObstacleKind::Blocker => (1.1, assets.telegraph_blocker.clone()),
        ObstacleKind::Jump => (0.55, assets.telegraph_jump.clone()),
        ObstacleKind::Slide => (0.55, assets.telegraph_slide.clone()),
        ObstacleKind::Oncoming => (1.8, assets.telegraph_oncoming.clone()),
    };

    commands
        .spawn((
            ObstacleEntity {
                kind,
                lane,
                half_len,
                dodged: false,
            },
            Transform::from_xyz(x, 0.0, z),
            Visibility::Visible,
        ))
        .with_children(|p| {
            // 0.2s Instant Readability Emissive Ground Strip ahead of obstacle
            p.spawn((
                Mesh3d(assets.strip_mesh.clone()),
                MeshMaterial3d(tele_mat.clone()),
                Transform::from_xyz(0.0, 0.04, -half_len - 2.6),
            ));

            match kind {
                ObstacleKind::Blocker => {
                    p.spawn((
                        Mesh3d(assets.blocker_mesh.clone()),
                        MeshMaterial3d(assets.body_dark_mat.clone()),
                        Transform::from_xyz(0.0, 1.25, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(assets.strip_mesh.clone()),
                        MeshMaterial3d(tele_mat),
                        Transform::from_xyz(0.0, 2.55, 0.0).with_scale(Vec3::new(0.88, 3.8, 0.54)),
                    ));
                }
                ObstacleKind::Jump => {
                    p.spawn((
                        Mesh3d(assets.jump_mesh.clone()),
                        MeshMaterial3d(assets.body_dark_mat.clone()),
                        Transform::from_xyz(0.0, 0.52, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(assets.strip_mesh.clone()),
                        MeshMaterial3d(tele_mat),
                        Transform::from_xyz(0.0, 1.12, 0.0).with_scale(Vec3::new(0.92, 4.2, 0.25)),
                    ));
                }
                ObstacleKind::Slide => {
                    p.spawn((
                        Mesh3d(assets.slide_pillar_mesh.clone()),
                        MeshMaterial3d(assets.body_dark_mat.clone()),
                        Transform::from_xyz(-1.1, 1.38, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(assets.slide_pillar_mesh.clone()),
                        MeshMaterial3d(assets.body_dark_mat.clone()),
                        Transform::from_xyz(1.1, 1.38, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(assets.slide_beam_mesh.clone()),
                        MeshMaterial3d(assets.body_dark_mat.clone()),
                        Transform::from_xyz(0.0, 2.1, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(assets.strip_mesh.clone()),
                        MeshMaterial3d(tele_mat),
                        Transform::from_xyz(0.0, 1.42, 0.0).with_scale(Vec3::new(0.96, 4.2, 0.25)),
                    ));
                }
                ObstacleKind::Oncoming => {
                    p.spawn((
                        Mesh3d(assets.oncoming_mesh.clone()),
                        MeshMaterial3d(tele_mat),
                        Transform::from_xyz(0.0, 0.95, 0.0),
                    ));
                }
            }
        });
}

fn update_obstacles_and_collisions(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<RunData>,
    mut next_state: ResMut<NextState<GameState>>,
    mut sfx: EventWriter<PlaySfx>,
    mut obs_q: Query<(Entity, &mut ObstacleEntity, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let speed = run.current_speed();

    for (entity, mut obs, mut tf) in &mut obs_q {
        let extra = if obs.kind == ObstacleKind::Oncoming {
            16.5
        } else {
            0.0
        };
        let prev_z = tf.translation.z;
        tf.translation.z -= (speed + extra) * dt;
        let z = tf.translation.z;

        // Swept Z overlap with hero at z = 0
        let z_hit = prev_z + obs.half_len >= -0.65 && z - obs.half_len <= 0.65;
        let same_lane = (run.x - lane_to_x(obs.lane)).abs() < 1.15;

        if z_hit && same_lane && run.jetpack_timer <= 0.0 {
            let cleared = match obs.kind {
                ObstacleKind::Jump => run.y > 1.05,
                ObstacleKind::Slide => run.slide_timer > 0.0,
                ObstacleKind::Blocker | ObstacleKind::Oncoming => false,
            };
            if !cleared {
                sfx.send(PlaySfx(SfxKind::Hit));
                commands.entity(entity).despawn_recursive();
                if run.resolve_hit() {
                    next_state.set(GameState::GameOver);
                    return;
                }
                continue;
            }
        }

        // Perfect Dodge detection when obstacle passes hero
        if !obs.dodged && z < -1.0 {
            obs.dodged = true;
            if (run.x - lane_to_x(obs.lane)).abs() < LANE_WIDTH * 1.15 {
                let is_oncoming = obs.kind == ObstacleKind::Oncoming;
                run.register_perfect_dodge(is_oncoming);
                sfx.send(PlaySfx(SfxKind::Dodge));
            }
        }

        if z < -14.0 {
            commands.entity(entity).despawn_recursive();
        }
    }
}

fn update_coins_and_powerups(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<RunData>,
    mut sfx: EventWriter<PlaySfx>,
    mut coin_q: Query<(Entity, &CoinEntity, &mut Transform)>,
    mut pu_q: Query<(Entity, &PowerUpEntity, &mut Transform), Without<CoinEntity>>,
) {
    let dt = time.delta_secs();
    let speed = run.current_speed();
    let hero_pos = Vec3::new(run.x, run.y + 1.1, 0.0);

    for (e, coin, mut tf) in &mut coin_q {
        tf.translation.z -= speed * dt;
        tf.rotate_y(4.5 * dt);

        if run.magnet_timer > 0.0 && tf.translation.distance(hero_pos) < 11.5 {
            let dir = (hero_pos - tf.translation).normalize_or_zero();
            tf.translation += dir * 32.0 * dt;
        }

        let pick_dist = if coin.is_sky { 2.2 } else { 1.45 };
        if tf.translation.distance(hero_pos) < pick_dist {
            run.run_coins += 1;
            let mult = if run.double_timer > 0.0 { 2.0 } else { 1.0 };
            run.score += 15.0 * run.combo_mult * mult;
            sfx.send(PlaySfx(SfxKind::Coin));
            commands.entity(e).despawn_recursive();
            continue;
        }

        if tf.translation.z < -12.0 {
            commands.entity(e).despawn_recursive();
        }
    }

    for (e, pu, mut tf) in &mut pu_q {
        tf.translation.z -= speed * dt;
        tf.translation.y = 1.35 + (run.time * 4.2 + tf.translation.z).sin() * 0.25;
        tf.rotate_y(2.8 * dt);

        if tf.translation.distance(hero_pos) < 1.85 {
            let kind = pu.kind;
            run.activate_powerup(kind);
            if kind == PowerUpKind::Jetpack {
                sfx.send(PlaySfx(SfxKind::Jetpack));
            } else {
                sfx.send(PlaySfx(SfxKind::PowerUp));
            }
            commands.entity(e).despawn_recursive();
            continue;
        }

        if tf.translation.z < -12.0 {
            commands.entity(e).despawn_recursive();
        }
    }
}

fn update_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut ParticleEntity, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut tf) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn_recursive();
            continue;
        }
        tf.translation += p.vel * dt;
        let s = (p.life / p.max_life).clamp(0.05, 1.0);
        tf.scale = Vec3::splat(s);
    }
}
