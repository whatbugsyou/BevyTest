use bevy::prelude::*;

const ARENA_SIZE: f32 = 600.0;
const HALF: f32 = ARENA_SIZE / 2.0;
const BULLET_SPEED: f32 = 300.0;
const BULLET_RADIUS: f32 = 5.0;
const SPAWN_INTERVAL: f32 = 0.1;
/// Half-amplitude of the directional swing in radians (±45°)
const SWING_AMP: f32 = std::f32::consts::FRAC_PI_4;
/// Swing oscillation frequency in Hz
const SWING_FREQ: f32 = 0.6;
/// Grid: 25 cols × 24 rows = 600 tiles (each tile 24×25 px)
const TILE_COLS: u32 = 25;
const TILE_ROWS: u32 = 24;
const TILE_W: f32 = ARENA_SIZE / TILE_COLS as f32; // 24.0 px
const TILE_H: f32 = ARENA_SIZE / TILE_ROWS as f32; // 25.0 px

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Arena: Red vs Blue".into(),
                resolution: (ARENA_SIZE, ARENA_SIZE).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(SpawnTimer(Timer::from_seconds(
            SPAWN_INTERVAL,
            TimerMode::Repeating,
        )))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                spawn_bullets,
                move_bullets,
                bullet_tile_collision.after(move_bullets),
            ),
        )
        .run();
}

// ── Resources ──────────────────────────────────────────────────────────────

#[derive(Resource)]
struct SpawnTimer(Timer);

/// Flat array of tile entities indexed by `row * TILE_COLS + col`.
#[derive(Resource)]
struct TileGrid(Vec<Entity>);

/// Shared material handles for fast tile recoloring.
#[derive(Resource)]
struct TileMaterials {
    red: Handle<ColorMaterial>,
    blue: Handle<ColorMaterial>,
}

// ── Components ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Team {
    Red,
    Blue,
}

#[derive(Component)]
struct Tile {
    team: Team,
}

#[derive(Component)]
struct Bullet {
    velocity: Vec2,
    team: Team,
}

// ── Setup ──────────────────────────────────────────────────────────────────

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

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
            let wx = cx - HALF;
            let wy = HALF - cy;

            // Dividing diagonal: top-right → bottom-left (screen space)
            // cx + cy < ARENA_SIZE  →  upper-left (red)
            // cx + cy >= ARENA_SIZE →  lower-right (blue)
            let team = if cx + cy < ARENA_SIZE { Team::Red } else { Team::Blue };
            let mat = if team == Team::Red { red_mat.clone() } else { blue_mat.clone() };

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
    commands.insert_resource(TileMaterials { red: red_mat, blue: blue_mat });
}

// ── Systems ────────────────────────────────────────────────────────────────

fn spawn_bullets(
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
        Transform::from_xyz(-HALF, HALF, 2.0),
        Bullet { velocity: dir * BULLET_SPEED, team: Team::Red },
    ));

    // Blue fires from lower-right corner toward upper-left
    commands.spawn((
        Mesh2d(bullet_mesh),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::srgb(0.4, 0.4, 1.0)))),
        Transform::from_xyz(HALF, -HALF, 2.0),
        Bullet { velocity: -dir * BULLET_SPEED, team: Team::Blue },
    ));
}

fn move_bullets(time: Res<Time>, mut query: Query<(&mut Bullet, &mut Transform)>) {
    let dt = time.delta_secs();
    let min_x = -HALF + BULLET_RADIUS;
    let max_x = HALF - BULLET_RADIUS;
    let min_y = -HALF + BULLET_RADIUS;
    let max_y = HALF - BULLET_RADIUS;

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

fn bullet_tile_collision(
    mut commands: Commands,
    bullets: Query<(Entity, &Transform, &Bullet)>,
    mut tiles: Query<(&mut Tile, &mut MeshMaterial2d<ColorMaterial>)>,
    tile_grid: Res<TileGrid>,
    tile_materials: Res<TileMaterials>,
) {
    for (bullet_entity, btransform, bullet) in &bullets {
        let p = btransform.translation;
        // Convert Bevy world → screen coordinates (Y-down, origin = arena top-left)
        let sx = p.x + HALF;
        let sy = HALF - p.y;

        if sx < 0.0 || sx >= ARENA_SIZE || sy < 0.0 || sy >= ARENA_SIZE {
            continue;
        }

        let col = ((sx / TILE_W) as u32).min(TILE_COLS - 1);
        let row = ((sy / TILE_H) as u32).min(TILE_ROWS - 1);
        let tile_entity = tile_grid.0[(row * TILE_COLS + col) as usize];

        if let Ok((mut tile, mut mat)) = tiles.get_mut(tile_entity) {
            if tile.team != bullet.team {
                // Capture the tile and destroy the bullet
                tile.team = bullet.team;
                mat.0 = if bullet.team == Team::Red {
                    tile_materials.red.clone()
                } else {
                    tile_materials.blue.clone()
                };
                commands.entity(bullet_entity).despawn();
            }
        }
    }
}
