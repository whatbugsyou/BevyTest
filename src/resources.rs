use bevy::prelude::*;

#[derive(Resource)]
pub struct SpawnTimer(pub Timer);

/// Flat array of tile entities indexed by `row * TILE_COLS + col`.
#[derive(Resource)]
pub struct TileGrid(pub Vec<Entity>);

/// Shared material handles for fast tile recoloring.
#[derive(Resource)]
pub struct TileMaterials {
    pub red: Handle<ColorMaterial>,
    pub blue: Handle<ColorMaterial>,
}
