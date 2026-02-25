use bevy::{prelude::*, window::PrimaryWindow};

use crate::components::*;
use crate::constants::*;
use crate::resources::*;

pub fn handle_setting_buttons(
    mut button_query: Query<
        (&Interaction, &mut BackgroundColor, &SettingAdjustButton),
        (Changed<Interaction>, With<Button>),
    >,
    mut settings: ResMut<FireSettings>,
) {
    for (interaction, mut bg, button) in &mut button_query {
        match *interaction {
            Interaction::Pressed => {
                match button.delta {
                    SettingDelta::BulletsPerShot(delta) => {
                        settings.adjust_bullets_per_shot(button.team, delta);
                    }
                    SettingDelta::BulletSpeedSteps(delta) => {
                        settings.adjust_bullet_speed(button.team, delta);
                    }
                }
                *bg = BackgroundColor(team_button_pressed_color(button.team));
            }
            Interaction::Hovered => {
                *bg = BackgroundColor(team_button_hover_color(button.team));
            }
            Interaction::None => {
                *bg = BackgroundColor(team_button_none_color(button.team));
            }
        }
    }
}

pub fn update_setting_value_text(
    settings: Res<FireSettings>,
    mut text_query: Query<(&mut Text, &SettingValueText)>,
) {
    for (mut text, setting_text) in &mut text_query {
        let team_settings = settings.team_settings(setting_text.team);
        *text = match setting_text.kind {
            SettingKind::BulletsPerShot => {
                Text::new(format!("{} / shot", team_settings.bullets_per_shot))
            }
            SettingKind::BulletSpeed => {
                Text::new(format!("{:.0} px/s", team_settings.bullet_speed))
            }
        };
    }
}

pub fn update_stats_text(
    time: Res<Time>,
    bullets: Query<&Bullet>,
    tiles: Query<&Tile>,
    settings: Res<FireSettings>,
    timer: Res<SpawnTimer>,
    mut text_query: Query<&mut Text, With<BulletCountText>>,
) {
    let mut red_bullets = 0_usize;
    let mut blue_bullets = 0_usize;
    for bullet in &bullets {
        match bullet.team {
            Team::Red => red_bullets += 1,
            Team::Blue => blue_bullets += 1,
        }
    }
    let total_bullets = red_bullets + blue_bullets;

    let mut red_tiles = 0_usize;
    for tile in &tiles {
        if tile.team == Team::Red {
            red_tiles += 1;
        }
    }
    let blue_tiles = TOTAL_TILES.saturating_sub(red_tiles);
    let red_tile_pct = red_tiles as f32 / TOTAL_TILES as f32 * 100.0;
    let blue_tile_pct = blue_tiles as f32 / TOTAL_TILES as f32 * 100.0;
    let red_settings = settings.team_settings(Team::Red);
    let blue_settings = settings.team_settings(Team::Blue);
    let interval_secs = timer.0.duration().as_secs_f32();
    let bullet_rate = if interval_secs > 0.0 {
        (red_settings.bullets_per_shot + blue_settings.bullets_per_shot) as f32 / interval_secs
    } else {
        0.0
    };
    let tile_lead = red_tiles as isize - blue_tiles as isize;
    for mut text in &mut text_query {
        *text = Text::new(format!(
            "Time         : {:7.1}s\nSpawn rate   : {:7.1}/s\nPer shot R/B : {:3} / {:3}\nSpeed R/B    : {:3.0} / {:3.0}\nBullets total: {:7}\n  Red / Blue : {:3} / {:3}\nTiles total  : {:7}\n  Red        : {:3} ({:5.1}%)\n  Blue       : {:3} ({:5.1}%)\nTile lead    : {:+7}",
            time.elapsed_secs(),
            bullet_rate,
            red_settings.bullets_per_shot,
            blue_settings.bullets_per_shot,
            red_settings.bullet_speed,
            blue_settings.bullet_speed,
            total_bullets,
            red_bullets,
            blue_bullets,
            TOTAL_TILES,
            red_tiles,
            red_tile_pct,
            blue_tiles,
            blue_tile_pct,
            tile_lead,
        ));
    }
}

fn team_button_none_color(team: Team) -> Color {
    match team {
        Team::Red => Color::srgb(0.27, 0.12, 0.14),
        Team::Blue => Color::srgb(0.12, 0.16, 0.3),
    }
}

fn team_button_hover_color(team: Team) -> Color {
    match team {
        Team::Red => Color::srgb(0.38, 0.17, 0.19),
        Team::Blue => Color::srgb(0.17, 0.23, 0.43),
    }
}

fn team_button_pressed_color(team: Team) -> Color {
    match team {
        Team::Red => Color::srgb(0.52, 0.24, 0.27),
        Team::Blue => Color::srgb(0.23, 0.31, 0.55),
    }
}

pub fn sync_camera_with_window(
    primary_window: Query<&Window, With<PrimaryWindow>>,
    mut camera_query: Query<&mut Transform, With<MainCamera>>,
) {
    let Ok(window) = primary_window.get_single() else {
        return;
    };
    let Ok(mut camera_transform) = camera_query.get_single_mut() else {
        return;
    };
    camera_transform.translation.x = ARENA_MIN_X + window.width() * 0.5;
    camera_transform.translation.y = 0.0;
}
