mod components;
mod constants;
mod resources;
mod systems;

use bevy::prelude::*;

use constants::*;
use resources::{FireSettings, SpawnTimer};
use systems::{
    bullet::{animate_fragments, bullet_tile_collision, move_bullets, spawn_bullets},
    setup::setup,
    ui::*,
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Arena: Red vs Blue".into(),
                resolution: (WINDOW_WIDTH, ARENA_SIZE).into(),
                resize_constraints: WindowResizeConstraints {
                    min_width: WINDOW_WIDTH,
                    min_height: ARENA_SIZE,
                    ..default()
                },
                ..default()
            }),
            ..default()
        }))
        .insert_resource(SpawnTimer(Timer::from_seconds(
            SPAWN_INTERVAL,
            TimerMode::Repeating,
        )))
        .insert_resource(FireSettings::default())
        .add_systems(Startup, setup)
        .add_systems(Update, sync_camera_with_window)
        .add_systems(
            Update,
            (
                spawn_bullets,
                move_bullets,
                bullet_tile_collision.after(move_bullets),
                animate_fragments,
                handle_setting_buttons,
                update_setting_value_text.after(handle_setting_buttons),
                update_stats_text,
            ),
        )
        .run();
}
