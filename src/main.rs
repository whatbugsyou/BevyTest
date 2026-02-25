use bevy::{
    prelude::*,
    render::{
        mesh::{Indices, PrimitiveTopology},
        render_asset::RenderAssetUsages,
    },
};

const ARENA_SIZE: f32 = 600.0;
const HALF: f32 = ARENA_SIZE / 2.0;
const BULLET_SPEED: f32 = 300.0;
const BULLET_RADIUS: f32 = 5.0;
const SPAWN_INTERVAL: f32 = 0.4;
/// Half-amplitude of the directional swing in radians (±45°)
const SWING_AMP: f32 = std::f32::consts::FRAC_PI_4;
/// Swing oscillation frequency in Hz
const SWING_FREQ: f32 = 0.6;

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
        .add_systems(Update, (spawn_bullets, move_bullets, despawn_bullets))
        .run();
}

// ── Resources ──────────────────────────────────────────────────────────────

#[derive(Resource)]
struct SpawnTimer(Timer);

// ── Components ─────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Team {
    Red,
    Blue,
}

#[derive(Component)]
struct Bullet {
    velocity: Vec2,
    #[allow(dead_code)]
    team: Team,
}

// ── Setup ──────────────────────────────────────────────────────────────────

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    // Red triangle: upper-left  (top-left → top-right → bottom-left)
    commands.spawn((
        Mesh2d(meshes.add(tri_mesh(
            Vec3::new(-HALF, HALF, 0.0),
            Vec3::new(HALF, HALF, 0.0),
            Vec3::new(-HALF, -HALF, 0.0),
        ))),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::srgba(0.80, 0.10, 0.10, 0.85)))),
        Transform::default(),
    ));

    // Blue triangle: lower-right  (top-right → bottom-left → bottom-right)
    commands.spawn((
        Mesh2d(meshes.add(tri_mesh(
            Vec3::new(HALF, HALF, 0.0),
            Vec3::new(-HALF, -HALF, 0.0),
            Vec3::new(HALF, -HALF, 0.0),
        ))),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::srgba(0.10, 0.10, 0.80, 0.85)))),
        Transform::default(),
    ));

    // Arena border (four white edges)
    let border = materials.add(ColorMaterial::from(Color::WHITE));
    let t = 3.0_f32;
    for (w, h, x, y) in [
        (ARENA_SIZE, t, 0.0_f32, HALF),
        (ARENA_SIZE, t, 0.0, -HALF),
        (t, ARENA_SIZE, -HALF, 0.0),
        (t, ARENA_SIZE, HALF, 0.0),
    ] {
        commands.spawn((
            Mesh2d(meshes.add(Rectangle::new(w, h))),
            MeshMaterial2d(border.clone()),
            Transform::from_xyz(x, y, 1.0),
        ));
    }

    // Corner markers
    let corner_size = 12.0_f32;
    let red_corner = materials.add(ColorMaterial::from(Color::srgb(1.0, 0.3, 0.3)));
    let blue_corner = materials.add(ColorMaterial::from(Color::srgb(0.3, 0.3, 1.0)));
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(corner_size, corner_size))),
        MeshMaterial2d(red_corner),
        Transform::from_xyz(-HALF, HALF, 2.0),
    ));
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(corner_size, corner_size))),
        MeshMaterial2d(blue_corner),
        Transform::from_xyz(HALF, -HALF, 2.0),
    ));
}

/// Build a flat triangle mesh from three vertices.
fn tri_mesh(a: Vec3, b: Vec3, c: Vec3) -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![[a.x, a.y, a.z], [b.x, b.y, b.z], [c.x, c.y, c.z]],
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0_f32, 0.0, 1.0]; 3],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32, 0.0]; 3]);
    mesh.insert_indices(Indices::U32(vec![0, 1, 2]));
    mesh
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
    let angle = base_angle + swing;
    let dir = Vec2::new(angle.cos(), angle.sin());

    // Red fires from upper-left corner toward lower-right
    commands.spawn((
        Mesh2d(bullet_mesh.clone()),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::srgb(1.0, 0.3, 0.3)))),
        Transform::from_xyz(-HALF, HALF, 2.0),
        Bullet {
            velocity: dir * BULLET_SPEED,
            team: Team::Red,
        },
    ));

    // Blue fires from lower-right corner toward upper-left
    commands.spawn((
        Mesh2d(bullet_mesh),
        MeshMaterial2d(materials.add(ColorMaterial::from(Color::srgb(0.3, 0.3, 1.0)))),
        Transform::from_xyz(HALF, -HALF, 2.0),
        Bullet {
            velocity: -dir * BULLET_SPEED,
            team: Team::Blue,
        },
    ));
}

fn move_bullets(time: Res<Time>, mut query: Query<(&Bullet, &mut Transform)>) {
    for (bullet, mut transform) in &mut query {
        transform.translation.x += bullet.velocity.x * time.delta_secs();
        transform.translation.y += bullet.velocity.y * time.delta_secs();
    }
}

fn despawn_bullets(mut commands: Commands, query: Query<(Entity, &Transform), With<Bullet>>) {
    for (entity, transform) in &query {
        let p = transform.translation;
        if p.x.abs() > HALF + 30.0 || p.y.abs() > HALF + 30.0 {
            commands.entity(entity).despawn();
        }
    }
}
