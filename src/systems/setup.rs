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
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(INFO_PANEL_WIDTH),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.92)),
    ));

    commands.spawn((
        Text::new("Stats loading..."),
        TextFont {
            font_size: 13.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(12.0),
            top: Val::Px(12.0),
            width: Val::Px(INFO_PANEL_WIDTH - 24.0),
            ..default()
        },
        BulletCountText,
    ));
}
