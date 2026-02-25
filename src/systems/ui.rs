use bevy::{prelude::*, window::PrimaryWindow};

use crate::components::*;
use crate::constants::*;

pub fn update_stats_text(
    time: Res<Time>,
    bullets: Query<&Bullet>,
    tiles: Query<&Tile>,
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
    let bullet_rate = 2.0 / SPAWN_INTERVAL;
    let tile_lead = red_tiles as isize - blue_tiles as isize;
    for mut text in &mut text_query {
        *text = Text::new(format!(
            "Time         : {:7.1}s\nSpawn rate   : {:7.1}/s\nBullets total: {:7}\n  Red / Blue : {:3} / {:3}\nTiles total  : {:7}\n  Red        : {:3} ({:5.1}%)\n  Blue       : {:3} ({:5.1}%)\nTile lead    : {:+7}",
            time.elapsed_secs(),
            bullet_rate,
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
