use bevy::prelude::*;

use crate::audio::{PlaySfx, SfxKind};
use crate::state::{Biome, GameState, PowerUpKind, RunData, COSTUMES};

#[derive(Component)]
pub struct HudRoot;

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct StatsText;

#[derive(Component)]
pub struct BiomeText;

#[derive(Component)]
pub struct PowerUpStatusText;

#[derive(Component)]
pub struct CalloutText;

#[derive(Component)]
pub struct OverlayRoot;

#[derive(Component, Debug, Clone, Copy)]
pub enum UiAction {
    StartRun,
    OpenGarage,
    Resume,
    Pause,
    ToggleMute,
    GaragePrev,
    GarageNext,
    GarageBuyOrEquip,
    BackToMenu,
}

#[derive(Component)]
pub struct GarageTitleText;

#[derive(Component)]
pub struct GarageActionText;

pub struct TerraUiPlugin;

impl Plugin for TerraUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_hud)
            .add_systems(OnEnter(GameState::Menu), spawn_menu_overlay)
            .add_systems(OnExit(GameState::Menu), clear_overlay)
            .add_systems(OnEnter(GameState::Paused), spawn_pause_overlay)
            .add_systems(OnExit(GameState::Paused), clear_overlay)
            .add_systems(OnEnter(GameState::GameOver), spawn_gameover_overlay)
            .add_systems(OnExit(GameState::GameOver), clear_overlay)
            .add_systems(OnEnter(GameState::Garage), spawn_garage_overlay)
            .add_systems(OnExit(GameState::Garage), clear_overlay)
            .add_systems(Update, (update_hud_text, handle_ui_buttons, update_garage_text));
    }
}

fn setup_hud(mut commands: Commands) {
    commands
        .spawn((
            HudRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::all(Val::Px(14.0)),
                ..default()
            },
        ))
        .with_children(|root| {
            // Top bar: Left stats card + Right power-ups & pause button
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                ..default()
            })
            .with_children(|top| {
                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                        row_gap: Val::Px(3.0),
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.07, 0.14, 0.78)),
                    BorderColor(Color::srgba(0.24, 0.88, 1.0, 0.45)),
                    BorderRadius::all(Val::Px(10.0)),
                ))
                .with_children(|card| {
                    card.spawn((
                        ScoreText,
                        Text::new("SKOR: 0"),
                        TextFont {
                            font_size: 24.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                    card.spawn((
                        StatsText,
                        Text::new("0 m | ALTIN: 0 | x1.00"),
                        TextFont {
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.86, 0.24)),
                    ));
                    card.spawn((
                        BiomeText,
                        Text::new("BIYOM: ORMAN | RIFT: 540m"),
                        TextFont {
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.42, 0.94, 1.0)),
                    ));
                });

                // Right column: Pause/Mute + active power-ups
                top.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|right| {
                    right
                        .spawn(Node {
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|btns| {
                            spawn_small_button(btns, "SES", UiAction::ToggleMute);
                            spawn_small_button(btns, "MOLA", UiAction::Pause);
                        });
                    right.spawn((
                        PowerUpStatusText,
                        Text::new(""),
                        TextFont {
                            font_size: 15.0,
                            ..default()
                        },
                        TextColor(PowerUpKind::Jetpack.color()),
                    ));
                });
            });

            // Center callout toast
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                margin: UiRect::bottom(Val::Percent(22.0)),
                ..default()
            })
            .with_children(|mid| {
                mid.spawn((
                    CalloutText,
                    Text::new(""),
                    TextFont {
                        font_size: 26.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.98, 0.62, 0.24)),
                ));
            });
        });
}

fn spawn_small_button(parent: &mut ChildBuilder, label: &str, action: UiAction) {
    parent
        .spawn((
            Button,
            action,
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.12, 0.22, 0.86)),
            BorderColor(Color::srgba(0.5, 0.8, 1.0, 0.5)),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn spawn_primary_button(parent: &mut ChildBuilder, label: &str, action: UiAction, accent: Color) {
    parent
        .spawn((
            Button,
            action,
            Node {
                min_width: Val::Px(210.0),
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(Val::Px(22.0), Val::Px(13.0)),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.14, 0.26, 0.92)),
            BorderColor(accent),
            BorderRadius::all(Val::Px(12.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn clear_overlay(mut commands: Commands, q: Query<Entity, With<OverlayRoot>>) {
    for e in &q {
        commands.entity(e).despawn_recursive();
    }
}

fn spawn_menu_overlay(mut commands: Commands, run: Res<RunData>) {
    commands
        .spawn((
            OverlayRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(16.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.10, 0.72)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("TERRA SHIFT v22.0"),
                TextFont {
                    font_size: 46.0,
                    ..default()
                },
                TextColor(Color::srgb(0.22, 0.94, 1.0)),
            ));
            p.spawn((
                Text::new("RUST + BEVY 0.15 PBR • HDR BLOOM • WASM"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.98, 0.58, 0.24)),
            ));
            p.spawn((
                Text::new(format!(
                    "EN IYI SKOR: {}  |  KASA: {} ALTIN",
                    run.best_score, run.total_coins
                )),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.86, 0.24)),
            ));
            spawn_primary_button(p, "KOSUYA BASLA", UiAction::StartRun, Color::srgb(0.22, 0.94, 1.0));
            spawn_primary_button(p, "3D GARAJ & KOSTUM", UiAction::OpenGarage, Color::srgb(1.0, 0.74, 0.22));
            p.spawn((
                Text::new("Klavye: A/D/W/S veya Oklar  •  Mobil: Kaydir"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.75, 0.82, 0.92)),
            ));
        });
}

fn spawn_pause_overlay(mut commands: Commands) {
    commands
        .spawn((
            OverlayRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.04, 0.10, 0.78)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("OYUN DURAKLATILDI"),
                TextFont {
                    font_size: 36.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            spawn_primary_button(p, "DEVAM ET", UiAction::Resume, Color::srgb(0.22, 0.94, 1.0));
            spawn_primary_button(p, "YENIDEN BASLA", UiAction::StartRun, Color::srgb(1.0, 0.58, 0.24));
            spawn_primary_button(p, "ANA MENU", UiAction::BackToMenu, Color::srgb(0.65, 0.72, 0.85));
        });
}

fn spawn_gameover_overlay(mut commands: Commands, run: Res<RunData>) {
    commands
        .spawn((
            OverlayRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.02, 0.05, 0.80)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("KOSU BITTI"),
                TextFont {
                    font_size: 42.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.34, 0.38)),
            ));
            p.spawn((
                Text::new(format!(
                    "SKOR: {}  |  MESAFE: {} m  |  +{} ALTIN",
                    run.score as u32, run.distance as u32, run.run_coins
                )),
                TextFont {
                    font_size: 20.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.86, 0.24)),
            ));
            p.spawn((
                Text::new(format!(
                    "REKOR: {}  |  TOPLAM KASA: {} ALTIN",
                    run.best_score, run.total_coins
                )),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
            spawn_primary_button(p, "TEKRAR KOS", UiAction::StartRun, Color::srgb(0.22, 0.94, 1.0));
            spawn_primary_button(p, "3D GARAJ", UiAction::OpenGarage, Color::srgb(1.0, 0.74, 0.22));
        });
}

fn spawn_garage_overlay(mut commands: Commands) {
    commands
        .spawn((
            OverlayRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::vertical(Val::Px(26.0)),
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn((
                GarageTitleText,
                Text::new("3D GARAJ"),
                TextFont {
                    font_size: 30.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.86, 0.24)),
            ));

            p.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|bot| {
                bot.spawn(Node {
                    column_gap: Val::Px(12.0),
                    ..default()
                })
                .with_children(|row| {
                    spawn_small_button(row, "< ONCEKI", UiAction::GaragePrev);
                    row.spawn((
                        Button,
                        UiAction::GarageBuyOrEquip,
                        Node {
                            padding: UiRect::axes(Val::Px(22.0), Val::Px(10.0)),
                            border: UiRect::all(Val::Px(2.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.10, 0.22, 0.34, 0.92)),
                        BorderColor(Color::srgb(0.22, 0.94, 1.0)),
                        BorderRadius::all(Val::Px(10.0)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            GarageActionText,
                            Text::new("SECILI"),
                            TextFont {
                                font_size: 18.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                    spawn_small_button(row, "SONRAKI >", UiAction::GarageNext);
                });
                spawn_small_button(bot, "ANA MENUYE DON", UiAction::BackToMenu);
            });
        });
}

fn update_hud_text(
    run: Res<RunData>,
    state: Res<State<GameState>>,
    mut hud_q: Query<&mut Visibility, With<HudRoot>>,
    mut score_q: Query<&mut Text, With<ScoreText>>,
    mut stats_q: Query<&mut Text, (With<StatsText>, Without<ScoreText>)>,
    mut biome_q: Query<&mut Text, (With<BiomeText>, Without<ScoreText>, Without<StatsText>)>,
    mut pu_q: Query<
        &mut Text,
        (
            With<PowerUpStatusText>,
            Without<ScoreText>,
            Without<StatsText>,
            Without<BiomeText>,
        ),
    >,
    mut callout_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<CalloutText>,
            Without<ScoreText>,
            Without<StatsText>,
            Without<BiomeText>,
            Without<PowerUpStatusText>,
        ),
    >,
) {
    let show_hud = matches!(*state.get(), GameState::Playing | GameState::Paused);
    if let Ok(mut v) = hud_q.get_single_mut() {
        *v = if show_hud {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    if !show_hud {
        return;
    }

    if let Ok(mut t) = score_q.get_single_mut() {
        t.0 = format!("SKOR: {}", run.score as u32);
    }
    if let Ok(mut t) = stats_q.get_single_mut() {
        t.0 = format!(
            "{} m  |  ALTIN: {}  |  x{:.2}",
            run.distance as u32, run.run_coins, run.combo_mult
        );
    }
    if let Ok(mut t) = biome_q.get_single_mut() {
        t.0 = format!(
            "BIYOM: {}  |  RIFT: {}m",
            run.biome.name(),
            Biome::meters_to_rift(run.distance) as u32
        );
    }
    if let Ok(mut t) = pu_q.get_single_mut() {
        let mut lines = Vec::new();
        if run.jetpack_timer > 0.0 {
            lines.push(format!("JETPACK: {:.1}s", run.jetpack_timer));
        }
        if run.chronos_timer > 0.0 {
            lines.push(format!("CHRONOS: {:.1}s", run.chronos_timer));
        }
        if run.hoverboard_timer > 0.0 {
            lines.push(format!("KAYKAY: {:.1}s", run.hoverboard_timer));
        }
        if run.magnet_timer > 0.0 {
            lines.push(format!("MIKNATIS: {:.1}s", run.magnet_timer));
        }
        if run.double_timer > 0.0 {
            lines.push(format!("2X PUAN: {:.1}s", run.double_timer));
        }
        if run.shield_active {
            lines.push("KALKAN: AKTIF".to_string());
        }
        t.0 = lines.join("\n");
    }
    if let Ok((mut t, mut col)) = callout_q.get_single_mut() {
        if run.callout_timer > 0.0 {
            t.0 = run.callout_text.clone();
            col.0 = run.callout_color;
        } else {
            t.0.clear();
        }
    }
}

fn update_garage_text(
    run: Res<RunData>,
    state: Res<State<GameState>>,
    mut title_q: Query<&mut Text, With<GarageTitleText>>,
    mut action_q: Query<&mut Text, (With<GarageActionText>, Without<GarageTitleText>)>,
) {
    if *state.get() != GameState::Garage {
        return;
    }
    let idx = run.garage_preview;
    let c = COSTUMES[idx];
    if let Ok(mut t) = title_q.get_single_mut() {
        t.0 = format!(
            "3D GARAJ: {} ({}/{})  •  KASA: {} ALTIN",
            c.name,
            idx + 1,
            COSTUMES.len(),
            run.total_coins
        );
    }
    if let Ok(mut t) = action_q.get_single_mut() {
        if run.selected_costume == idx {
            t.0 = "SECILI".to_string();
        } else if run.unlocked_costumes[idx] {
            t.0 = "KUSAN".to_string();
        } else {
            t.0 = format!("AC ({} ALTIN)", c.price);
        }
    }
}

fn handle_ui_buttons(
    mut q: Query<(&Interaction, &UiAction, &mut BackgroundColor), Changed<Interaction>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut run: ResMut<RunData>,
    mut sfx: EventWriter<PlaySfx>,
) {
    for (interaction, action, mut bg) in &mut q {
        match *interaction {
            Interaction::Pressed => {
                bg.0 = Color::srgba(0.18, 0.34, 0.52, 0.96);
                match action {
                    UiAction::StartRun => {
                        run.reset_run(20261217);
                        next_state.set(GameState::Playing);
                    }
                    UiAction::OpenGarage => {
                        run.garage_preview = run.selected_costume;
                        run.costume_dirty = true;
                        next_state.set(GameState::Garage);
                    }
                    UiAction::Resume => next_state.set(GameState::Playing),
                    UiAction::Pause => {
                        if *state.get() == GameState::Playing {
                            next_state.set(GameState::Paused);
                        }
                    }
                    UiAction::ToggleMute => {
                        run.muted = !run.muted;
                    }
                    UiAction::GaragePrev => {
                        run.garage_preview =
                            (run.garage_preview + COSTUMES.len() - 1) % COSTUMES.len();
                        run.costume_dirty = true;
                        sfx.send(PlaySfx(SfxKind::Lane));
                    }
                    UiAction::GarageNext => {
                        run.garage_preview = (run.garage_preview + 1) % COSTUMES.len();
                        run.costume_dirty = true;
                        sfx.send(PlaySfx(SfxKind::Lane));
                    }
                    UiAction::GarageBuyOrEquip => {
                        let idx = run.garage_preview;
                        if run.buy_or_equip_costume(idx) {
                            sfx.send(PlaySfx(SfxKind::PowerUp));
                        }
                    }
                    UiAction::BackToMenu => {
                        run.costume_dirty = true;
                        next_state.set(GameState::Menu);
                    }
                }
            }
            Interaction::Hovered => {
                bg.0 = Color::srgba(0.12, 0.22, 0.38, 0.94);
            }
            Interaction::None => {
                bg.0 = Color::srgba(0.08, 0.14, 0.26, 0.92);
            }
        }
    }
}
