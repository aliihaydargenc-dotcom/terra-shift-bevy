use bevy::core_pipeline::bloom::Bloom;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;

use crate::state::{Biome, GameState, RunData, LANE_WIDTH};
use crate::textures::{generate_procedural_textures, ProceduralTextures};

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct HeroGlowLight;

#[derive(Component)]
pub struct TerrainFloor;

#[derive(Component)]
pub struct LaneDash {
    pub base_z: f32,
}

#[derive(Component)]
pub struct ScenerySlot {
    pub index: usize,
    pub side: f32,
}

#[derive(Component)]
pub struct OverpassArch {
    pub index: usize,
}

#[derive(Component)]
pub struct CyberSearchlight {
    pub index: usize,
}

#[derive(Resource)]
pub struct WorldMaterials {
    pub terrain: Handle<StandardMaterial>,
    pub lane_dash: Handle<StandardMaterial>,
    pub scenery_forest_trunk: Handle<StandardMaterial>,
    pub scenery_forest_crown: Handle<StandardMaterial>,
    pub scenery_city: Handle<StandardMaterial>,
    pub scenery_cyber: Handle<StandardMaterial>,
    pub arch_city: Handle<StandardMaterial>,
    pub arch_cyber: Handle<StandardMaterial>,
    pub searchlight_cyan: Handle<StandardMaterial>,
    pub searchlight_magenta: Handle<StandardMaterial>,
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_world)
            .add_systems(Update, (update_camera_and_lighting, update_scrolling_world));
    }
}

fn setup_world(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let textures = generate_procedural_textures(&mut images);

    let road_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.94, 0.98),
        base_color_texture: Some(textures.road_asphalt.clone()),
        perceptual_roughness: 0.72,
        metallic: 0.12,
        ..default()
    });

    let terrain_mat = materials.add(StandardMaterial {
        base_color: Biome::Forest.terrain_color(),
        perceptual_roughness: 0.92,
        ..default()
    });

    let lane_dash_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.4, 1.0, 0.9),
        emissive: Biome::Forest.lane_emissive(),
        ..default()
    });

    let world_mats = WorldMaterials {
        terrain: terrain_mat.clone(),
        lane_dash: lane_dash_mat.clone(),
        scenery_forest_trunk: materials.add(StandardMaterial {
            base_color: Color::srgb(0.30, 0.20, 0.12),
            perceptual_roughness: 0.9,
            ..default()
        }),
        scenery_forest_crown: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.50, 0.22),
            perceptual_roughness: 0.8,
            ..default()
        }),
        scenery_city: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(textures.city_windows.clone()),
            emissive: LinearRgba::new(0.28, 0.20, 0.10, 1.0),
            perceptual_roughness: 0.45,
            metallic: 0.35,
            ..default()
        }),
        scenery_cyber: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(textures.cyber_grid.clone()),
            emissive: LinearRgba::new(0.18, 0.85, 1.45, 1.0),
            perceptual_roughness: 0.28,
            metallic: 0.65,
            ..default()
        }),
        arch_city: materials.add(StandardMaterial {
            base_color: Color::srgb(0.38, 0.42, 0.50),
            metallic: 0.5,
            perceptual_roughness: 0.4,
            ..default()
        }),
        arch_cyber: materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.92, 1.0),
            emissive: LinearRgba::new(0.3, 2.2, 3.0, 1.0),
            ..default()
        }),
        searchlight_cyan: materials.add(StandardMaterial {
            base_color: Color::srgba(0.14, 0.94, 1.0, 0.26),
            emissive: LinearRgba::new(0.3, 2.6, 3.2, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        searchlight_magenta: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.16, 0.72, 0.26),
            emissive: LinearRgba::new(3.0, 0.3, 2.2, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    };

    // Sky clear color & Ambient light
    commands.insert_resource(ClearColor(Biome::Forest.sky_color()));
    commands.insert_resource(AmbientLight {
        color: Biome::Forest.ambient_color(),
        brightness: 420.0,
    });

    // HDR 3D Camera with ACES Filmic Tonemapping, GPU Bloom, and Distance Fog
    commands.spawn((
        MainCamera,
        Camera3d::default(),
        Camera {
            hdr: true,
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 60.0_f32.to_radians(),
            near: 0.1,
            far: 240.0,
            ..default()
        }),
        Tonemapping::AcesFitted,
        Bloom::NATURAL,
        Msaa::Off,
        DistanceFog {
            color: Biome::Forest.fog_color(),
            falloff: FogFalloff::Linear {
                start: 38.0,
                end: 145.0,
            },
            ..default()
        },
        Transform::from_xyz(0.0, 4.4, -7.8).looking_at(Vec3::new(0.0, 1.4, 20.0), Vec3::Y),
    ));

    // Dynamic Directional Sun/Sunset/Cyber Light
    commands.spawn((
        SunLight,
        DirectionalLight {
            color: Biome::Forest.sun_color(),
            illuminance: 14_000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(14.0, 26.0, -12.0).looking_at(Vec3::new(0.0, 0.0, 25.0), Vec3::Y),
    ));

    // Hero accent dynamic point light (pulses with power-ups & rift)
    commands.spawn((
        HeroGlowLight,
        PointLight {
            color: Color::srgb(0.4, 0.9, 1.0),
            intensity: 18_000.0,
            range: 18.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 3.0, 0.0),
    ));

    // Ground terrain plane & 3-lane PBR asphalt deck
    commands.spawn((
        TerrainFloor,
        Mesh3d(meshes.add(Cuboid::new(140.0, 0.6, 220.0))),
        MeshMaterial3d(terrain_mat),
        Transform::from_xyz(0.0, -0.45, 78.0),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(LANE_WIDTH * 3.3, 0.22, 220.0))),
        MeshMaterial3d(road_mat),
        Transform::from_xyz(0.0, -0.11, 78.0),
    ));

    // Glowing scrolling lane dashes
    let dash_mesh = meshes.add(Cuboid::new(0.14, 0.05, 4.4));
    for lane_x in [-LANE_WIDTH * 0.5, LANE_WIDTH * 0.5] {
        for seg in 0..16 {
            let bz = seg as f32 * 10.0;
            commands.spawn((
                LaneDash { base_z: bz },
                Mesh3d(dash_mesh.clone()),
                MeshMaterial3d(lane_dash_mat.clone()),
                Transform::from_xyz(lane_x, 0.02, bz),
            ));
        }
    }

    // Side Scenery Pillars / Towers (mutated by active biome)
    let tower_mesh = meshes.add(Cuboid::new(4.4, 1.0, 4.4));
    for idx in 0..9 {
        for side in [-1.0_f32, 1.0] {
            let h = 9.0 + ((idx * 7) % 6) as f32 * 2.4;
            let px = side * (LANE_WIDTH * 2.45 + 3.2);
            let pz = idx as f32 * 18.0;
            commands.spawn((
                ScenerySlot { index: idx, side },
                Mesh3d(tower_mesh.clone()),
                MeshMaterial3d(world_mats.scenery_forest_crown.clone()),
                Transform::from_xyz(px, h * 0.5, pz).with_scale(Vec3::new(1.0, h, 1.0)),
            ));
        }
    }

    // Highway / Neon Hologram Overpass Arches (visible in City & Cyberpunk)
    let arch_beam = meshes.add(Cuboid::new(11.6, 0.5, 0.6));
    let arch_pillar = meshes.add(Cuboid::new(0.5, 7.6, 0.5));
    for idx in 0..4 {
        let pz = idx as f32 * 36.0 + 18.0;
        commands
            .spawn((
                OverpassArch { index: idx },
                Transform::from_xyz(0.0, 0.0, pz),
                Visibility::Hidden,
            ))
            .with_children(|p| {
                p.spawn((
                    Mesh3d(arch_pillar.clone()),
                    MeshMaterial3d(world_mats.arch_city.clone()),
                    Transform::from_xyz(-5.5, 3.8, 0.0),
                ));
                p.spawn((
                    Mesh3d(arch_pillar.clone()),
                    MeshMaterial3d(world_mats.arch_city.clone()),
                    Transform::from_xyz(5.5, 3.8, 0.0),
                ));
                p.spawn((
                    Mesh3d(arch_beam.clone()),
                    MeshMaterial3d(world_mats.arch_city.clone()),
                    Transform::from_xyz(0.0, 7.6, 0.0),
                ));
            });
    }

    // Cyberpunk Sweeping Neon Searchlights (visible in Cyberpunk)
    let beam_mesh = meshes.add(Cone::new(3.2, 42.0));
    for idx in 0..4 {
        let mat = if idx % 2 == 0 {
            world_mats.searchlight_cyan.clone()
        } else {
            world_mats.searchlight_magenta.clone()
        };
        let x = -22.0 + idx as f32 * 14.5;
        commands.spawn((
            CyberSearchlight { index: idx },
            Mesh3d(beam_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(x, 18.0, 88.0),
            Visibility::Hidden,
        ));
    }

    commands.insert_resource(textures);
    commands.insert_resource(world_mats);
}

fn update_camera_and_lighting(
    run: Res<RunData>,
    state: Res<State<GameState>>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<AmbientLight>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    world_mats: Res<WorldMaterials>,
    mut cam_q: Query<(&mut Transform, &mut Projection, &mut DistanceFog), With<MainCamera>>,
    mut sun_q: Query<&mut DirectionalLight, With<SunLight>>,
    mut glow_q: Query<(&mut Transform, &mut PointLight), (With<HeroGlowLight>, Without<MainCamera>)>,
) {
    let biome = run.biome;
    clear_color.0 = biome.sky_color();
    ambient.color = biome.ambient_color();

    if let Some(m) = materials.get_mut(&world_mats.terrain) {
        m.base_color = biome.terrain_color();
    }
    if let Some(m) = materials.get_mut(&world_mats.lane_dash) {
        m.emissive = biome.lane_emissive();
    }

    if let Ok(mut sun) = sun_q.get_single_mut() {
        sun.color = biome.sun_color();
        sun.illuminance = match biome {
            Biome::Forest => 15_000.0,
            Biome::City => 12_500.0,
            Biome::Cyberpunk => 6_500.0,
        };
    }

    if let Ok((mut glow_tf, mut glow_light)) = glow_q.get_single_mut() {
        let target_x = if *state.get() == GameState::Garage {
            0.0
        } else {
            run.x
        };
        let target_y = if *state.get() == GameState::Garage {
            2.4
        } else {
            run.y + 2.2
        };
        glow_tf.translation = Vec3::new(target_x, target_y, 0.8);
        glow_light.color = if run.jetpack_timer > 0.0 {
            Color::srgb(1.0, 0.56, 0.18)
        } else if run.chronos_timer > 0.0 {
            Color::srgb(0.72, 0.36, 1.0)
        } else if run.shield_active {
            Color::srgb(0.18, 0.90, 1.0)
        } else if Biome::is_rift_approach(run.distance) {
            Color::srgb(1.0, 0.25, 0.85)
        } else {
            Color::srgb(0.45, 0.92, 1.0)
        };
    }

    if let Ok((mut cam_tf, mut proj, mut fog)) = cam_q.get_single_mut() {
        fog.color = biome.fog_color();

        if *state.get() == GameState::Garage {
            let a = run.time * 0.75;
            let pos = Vec3::new(a.sin() * 4.8, 2.35, a.cos() * 4.8);
            *cam_tf = Transform::from_translation(pos).looking_at(Vec3::new(0.0, 1.25, 0.0), Vec3::Y);
        } else {
            let shake = run.trauma * run.trauma * 0.38;
            let sx = (run.time * 47.0).sin() * shake;
            let sy = (run.time * 59.0).cos() * shake;
            let pos = Vec3::new(run.x * 0.55 + sx, 4.35 + run.y * 0.72 + sy, -7.8);
            let look = Vec3::new(run.x * 0.75, 1.35 + run.y * 0.78, 18.0);
            *cam_tf = Transform::from_translation(pos).looking_at(look, Vec3::Y);
        }

        if let Projection::Perspective(ref mut p) = *proj {
            let target_fov = run.target_fov_deg().to_radians();
            p.fov += (target_fov - p.fov) * 0.12;
        }
    }
}

fn update_scrolling_world(
    run: Res<RunData>,
    world_mats: Res<WorldMaterials>,
    mut dash_q: Query<(&LaneDash, &mut Transform)>,
    mut scenery_q: Query<
        (&ScenerySlot, &mut Transform, &mut MeshMaterial3d<StandardMaterial>),
        Without<LaneDash>,
    >,
    mut arch_q: Query<
        (&OverpassArch, &mut Transform, &mut Visibility, &Children),
        (Without<LaneDash>, Without<ScenerySlot>),
    >,
    mut arch_child_mat_q: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (Without<ScenerySlot>, Without<OverpassArch>),
    >,
    mut beam_q: Query<
        (&CyberSearchlight, &mut Transform, &mut Visibility),
        (Without<LaneDash>, Without<ScenerySlot>, Without<OverpassArch>),
    >,
) {
    let scroll = run.distance % 10.0;
    for (dash, mut tf) in &mut dash_q {
        tf.translation.z = dash.base_z - scroll;
    }

    let prop_scroll = run.distance % 18.0;
    let target_scenery_mat = match run.biome {
        Biome::Forest => world_mats.scenery_forest_crown.clone(),
        Biome::City => world_mats.scenery_city.clone(),
        Biome::Cyberpunk => world_mats.scenery_cyber.clone(),
    };
    for (slot, mut tf, mut mat) in &mut scenery_q {
        let z = slot.index as f32 * 18.0 - prop_scroll;
        let h = match run.biome {
            Biome::Forest => 5.5 + ((slot.index * 5) % 4) as f32 * 1.4,
            Biome::City => 10.5 + ((slot.index * 7) % 6) as f32 * 2.4,
            Biome::Cyberpunk => 13.0 + ((slot.index * 5) % 5) as f32 * 2.8,
        };
        tf.translation.z = z;
        tf.translation.y = h * 0.5;
        tf.scale = Vec3::new(1.0, h, 1.0);
        if mat.0 != target_scenery_mat {
            mat.0 = target_scenery_mat.clone();
        }
    }

    let arch_scroll = run.distance % 36.0;
    let arch_vis = if run.biome == Biome::Forest {
        Visibility::Hidden
    } else {
        Visibility::Visible
    };
    let arch_mat = if run.biome == Biome::Cyberpunk {
        world_mats.arch_cyber.clone()
    } else {
        world_mats.arch_city.clone()
    };
    for (arch, mut tf, mut vis, children) in &mut arch_q {
        tf.translation.z = arch.index as f32 * 36.0 + 18.0 - arch_scroll;
        *vis = arch_vis;
        for &child in children.iter() {
            if let Ok(mut cmat) = arch_child_mat_q.get_mut(child) {
                if cmat.0 != arch_mat {
                    cmat.0 = arch_mat.clone();
                }
            }
        }
    }

    let beam_vis = if run.biome == Biome::Cyberpunk {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for (beam, mut tf, mut vis) in &mut beam_q {
        *vis = beam_vis;
        let sweep = (run.time * (0.85 + beam.index as f32 * 0.22) + beam.index as f32).sin() * 0.42;
        tf.rotation = Quat::from_rotation_z(sweep);
    }
}
