use bevy::prelude::*;

use crate::components::*;
use crate::constants::*;
use crate::resources::*;

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((Camera2d, MainCamera));

    let red_mat = materials.add(ColorMaterial::from(Color::srgb(0.75, 0.12, 0.12)));
    let blue_mat = materials.add(ColorMaterial::from(Color::srgb(0.12, 0.12, 0.75)));
    // Shared mesh; 1 px inset creates a thin gap between adjacent tiles.
    let tile_mesh = meshes.add(Rectangle::new(TILE_W - 1.0, TILE_H - 1.0));

    let mut grid = Vec::with_capacity((TILE_COLS * TILE_ROWS) as usize);

    for row in 0..TILE_ROWS {
        for col in 0..TILE_COLS {
            // Tile center in screen space (Y-down, origin = arena top-left)
            let cx = (col as f32 + 0.5) * TILE_W;
            let cy = (row as f32 + 0.5) * TILE_H;
            // Convert to Bevy world space (Y-up, origin = arena center)
            let wx = ARENA_MIN_X + cx;
            let wy = ARENA_MAX_Y - cy;

            // Dividing diagonal: top-right → bottom-left (screen space)
            // cx + cy < ARENA_SIZE  →  upper-left (red)
            // cx + cy >= ARENA_SIZE →  lower-right (blue)
            let team = if cx + cy < ARENA_SIZE {
                Team::Red
            } else {
                Team::Blue
            };
            let mat = if team == Team::Red {
                red_mat.clone()
            } else {
                blue_mat.clone()
            };

            let e = commands
                .spawn((
                    Mesh2d(tile_mesh.clone()),
                    MeshMaterial2d(mat),
                    Transform::from_xyz(wx, wy, 0.0),
                    Tile { team },
                ))
                .id();
            grid.push(e);
        }
    }

    commands.insert_resource(TileGrid(grid));
    commands.insert_resource(TileMaterials {
        red: red_mat,
        blue: blue_mat,
    });

    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(INFO_PANEL_WIDTH),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(12.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.92)),
        ))
        .with_children(|panel| {
            panel.spawn((
                Text::new("Stats loading..."),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    width: Val::Percent(100.0),
                    ..default()
                },
                BulletCountText,
            ));

            panel.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(1.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.18)),
            ));

            panel.spawn((
                Text::new("Fire settings"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.9, 0.9, 0.95)),
            ));

            spawn_setting_control(
                panel,
                "Bullets per shot",
                SettingKind::BulletsPerShot,
                SettingDelta::BulletsPerShot(-1),
                SettingDelta::BulletsPerShot(1),
            );
            spawn_setting_control(
                panel,
                "Bullet speed",
                SettingKind::BulletSpeed,
                SettingDelta::BulletSpeedSteps(-1),
                SettingDelta::BulletSpeedSteps(1),
            );
        });
}

fn spawn_setting_control(
    parent: &mut ChildBuilder,
    title: &str,
    kind: SettingKind,
    minus_delta: SettingDelta,
    plus_delta: SettingDelta,
) {
    parent
        .spawn((Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        },))
        .with_children(|column| {
            column.spawn((
                Text::new(title),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(Color::srgb(0.82, 0.84, 0.9)),
            ));
            for team in [Team::Red, Team::Blue] {
                column
                    .spawn((Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        ..default()
                    },))
                    .with_children(|row| {
                        row.spawn((
                            Text::new(team_label(team)),
                            TextFont {
                                font_size: 11.0,
                                ..default()
                            },
                            TextColor(team_text_color(team)),
                            Node {
                                min_width: Val::Px(34.0),
                                ..default()
                            },
                        ));
                        spawn_adjust_button(row, "-", team, minus_delta);
                        row.spawn((
                            Text::new(""),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                            Node {
                                min_width: Val::Px(56.0),
                                ..default()
                            },
                            SettingValueText { kind, team },
                        ));
                        spawn_adjust_button(row, "+", team, plus_delta);
                    });
            }
        });
}

fn spawn_adjust_button(parent: &mut ChildBuilder, label: &str, team: Team, delta: SettingDelta) {
    parent
        .spawn((
            Button,
            Node {
                width: Val::Px(28.0),
                height: Val::Px(28.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BorderColor(team_button_border_color(team)),
            BackgroundColor(team_button_idle_color(team)),
            SettingAdjustButton { delta, team },
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font_size: 18.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

fn team_label(team: Team) -> &'static str {
    match team {
        Team::Red => "Red",
        Team::Blue => "Blue",
    }
}

fn team_text_color(team: Team) -> Color {
    match team {
        Team::Red => Color::srgb(0.95, 0.45, 0.45),
        Team::Blue => Color::srgb(0.45, 0.6, 1.0),
    }
}

fn team_button_border_color(team: Team) -> Color {
    match team {
        Team::Red => Color::srgba(1.0, 0.45, 0.45, 0.65),
        Team::Blue => Color::srgba(0.45, 0.6, 1.0, 0.65),
    }
}

fn team_button_idle_color(team: Team) -> Color {
    match team {
        Team::Red => Color::srgb(0.27, 0.12, 0.14),
        Team::Blue => Color::srgb(0.12, 0.16, 0.3),
    }
}
