pub const ARENA_SIZE: f32 = 600.0;
pub const HALF: f32 = ARENA_SIZE / 2.0;
pub const INFO_PANEL_WIDTH: f32 = 240.0;
pub const WINDOW_WIDTH: f32 = ARENA_SIZE + INFO_PANEL_WIDTH;
pub const ARENA_CENTER_X: f32 = -INFO_PANEL_WIDTH / 2.0;
pub const ARENA_MIN_X: f32 = ARENA_CENTER_X - HALF;
pub const ARENA_MAX_X: f32 = ARENA_CENTER_X + HALF;
pub const ARENA_MIN_Y: f32 = -HALF;
pub const ARENA_MAX_Y: f32 = HALF;
pub const BULLET_SPEED: f32 = 300.0;
pub const BULLET_RADIUS: f32 = 5.0;
pub const SPAWN_INTERVAL: f32 = 0.1;
/// Half-amplitude of the directional swing in radians (±45°)
pub const SWING_AMP: f32 = std::f32::consts::FRAC_PI_4;
/// Swing oscillation frequency in Hz
pub const SWING_FREQ: f32 = 0.6;
/// Grid: 25 cols × 24 rows = 600 tiles (each tile 24×25 px)
pub const TILE_COLS: u32 = 25;
pub const TILE_ROWS: u32 = 24;
pub const TILE_W: f32 = ARENA_SIZE / TILE_COLS as f32; // 24.0 px
pub const TILE_H: f32 = ARENA_SIZE / TILE_ROWS as f32; // 25.0 px
pub const TOTAL_TILES: usize = (TILE_COLS * TILE_ROWS) as usize;

/// Shatter animation: number of fragments per hit
pub const FRAGMENT_COUNT: u32 = 8;
/// Fragment lifetime in seconds
pub const FRAGMENT_LIFETIME: f32 = 0.35;
/// Fragment initial speed in px/s
pub const FRAGMENT_SPEED: f32 = 110.0;
/// Fragment square size in px
pub const FRAGMENT_SIZE: f32 = 5.0;
