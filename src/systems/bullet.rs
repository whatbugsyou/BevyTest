use bevy::prelude::*;

use crate::components::*;
use crate::constants::*;
use crate::resources::*;

pub fn spawn_bullets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    time: Res<Time>,
    mut timer: ResMut<SpawnTimer>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }

    let bullet_mesh = meshes.add(Circle::new(BULLET_RADIUS));

    // Base angle: diagonal from upper-left to lower-right = -45° in Bevy coords (Y-up)
    let base_angle: f32 = -std::f32::consts::FRAC_PI_4;
    let swing = SWING_AMP * (time.elapsed_secs() * SWING_FREQ * std::f32::consts::TAU).sin();
    let dir = Vec2::from_angle(base_angle + swing);

    // Red fires from upper-left corner toward lower-right
    commands.spawn((
        Mesh2d(bullet_mesh.clone()),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::srgb(1.0, 0.4, 0.4)))),
        Transform::from_xyz(ARENA_MIN_X, ARENA_MAX_Y, 2.0),
        Bullet { velocity: dir * BULLET_SPEED, team: Team::Red },
    ));

    // Blue fires from lower-right corner toward upper-left
    commands.spawn((
        Mesh2d(bullet_mesh),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::srgb(0.4, 0.4, 1.0)))),
        Transform::from_xyz(ARENA_MAX_X, ARENA_MIN_Y, 2.0),
        Bullet { velocity: -dir * BULLET_SPEED, team: Team::Blue },
    ));
}

pub fn move_bullets(time: Res<Time>, mut query: Query<(&mut Bullet, &mut Transform)>) {
    let dt = time.delta_secs();
    let min_x = ARENA_MIN_X + BULLET_RADIUS;
    let max_x = ARENA_MAX_X - BULLET_RADIUS;
    let min_y = ARENA_MIN_Y + BULLET_RADIUS;
    let max_y = ARENA_MAX_Y - BULLET_RADIUS;

    for (mut bullet, mut transform) in &mut query {
        transform.translation.x += bullet.velocity.x * dt;
        transform.translation.y += bullet.velocity.y * dt;

        if transform.translation.x <= min_x {
            transform.translation.x = min_x;
            bullet.velocity.x = bullet.velocity.x.abs();
        } else if transform.translation.x >= max_x {
            transform.translation.x = max_x;
            bullet.velocity.x = -bullet.velocity.x.abs();
        }

        if transform.translation.y <= min_y {
            transform.translation.y = min_y;
            bullet.velocity.y = bullet.velocity.y.abs();
        } else if transform.translation.y >= max_y {
            transform.translation.y = max_y;
            bullet.velocity.y = -bullet.velocity.y.abs();
        }
    }
}

pub fn bullet_tile_collision(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    bullets: Query<(Entity, &Transform, &Bullet)>,
    mut tiles: Query<(&mut Tile, &mut MeshMaterial2d<ColorMaterial>, &Transform), Without<Bullet>>,
    tile_grid: Res<TileGrid>,
    tile_materials: Res<TileMaterials>,
) {
    for (bullet_entity, btransform, bullet) in &bullets {
        let p = btransform.translation;
        // Convert Bevy world → screen coordinates (Y-down, origin = arena top-left)
        let sx = p.x - ARENA_MIN_X;
        let sy = ARENA_MAX_Y - p.y;

        if sx < 0.0 || sx >= ARENA_SIZE || sy < 0.0 || sy >= ARENA_SIZE {
            continue;
        }

        let col = ((sx / TILE_W) as u32).min(TILE_COLS - 1);
        let row = ((sy / TILE_H) as u32).min(TILE_ROWS - 1);
        let tile_entity = tile_grid.0[(row * TILE_COLS + col) as usize];

        if let Ok((mut tile, mut mat, tile_transform)) = tiles.get_mut(tile_entity) {
            if tile.team != bullet.team {
                let old_team = tile.team;

                // Capture the tile and destroy the bullet
                tile.team = bullet.team;
                mat.0 = if bullet.team == Team::Red {
                    tile_materials.red.clone()
                } else {
                    tile_materials.blue.clone()
                };
                commands.entity(bullet_entity).despawn();

                // Spawn shatter fragments at the tile position
                let frag_color = if old_team == Team::Red {
                    Color::srgb(0.75, 0.12, 0.12)
                } else {
                    Color::srgb(0.12, 0.12, 0.75)
                };
                let frag_mesh = meshes.add(Rectangle::new(FRAGMENT_SIZE, FRAGMENT_SIZE));
                let pos = tile_transform.translation;

                for i in 0..FRAGMENT_COUNT {
                    let angle =
                        (i as f32 / FRAGMENT_COUNT as f32) * std::f32::consts::TAU;
                    let velocity = Vec2::from_angle(angle) * FRAGMENT_SPEED;
                    commands.spawn((
                        Mesh2d(frag_mesh.clone()),
                        MeshMaterial2d(
                            materials.add(ColorMaterial::from(frag_color)),
                        ),
                        Transform::from_xyz(pos.x, pos.y, 1.5),
                        TileFragment {
                            velocity,
                            lifetime: FRAGMENT_LIFETIME,
                            max_lifetime: FRAGMENT_LIFETIME,
                        },
                    ));
                }
            }
        }
    }
}

pub fn animate_fragments(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut TileFragment, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut frag, mut transform) in &mut query {
        frag.lifetime -= dt;
        if frag.lifetime <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation.x += frag.velocity.x * dt;
        transform.translation.y += frag.velocity.y * dt;
        // Shrink fragment proportionally to remaining lifetime
        let ratio = frag.lifetime / frag.max_lifetime;
        transform.scale = Vec3::splat(ratio);
    }
}
