use bevy::prelude::*;

use crate::constants::BULLET_SPEED;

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

#[derive(Resource)]
pub struct FireSettings {
    pub red: TeamFireSettings,
    pub blue: TeamFireSettings,
}

#[derive(Clone, Copy)]
pub struct TeamFireSettings {
    pub bullets_per_shot: u32,
    pub bullet_speed: f32,
}

impl Default for FireSettings {
    fn default() -> Self {
        Self {
            red: TeamFireSettings {
                bullets_per_shot: 1,
                bullet_speed: BULLET_SPEED,
            },
            blue: TeamFireSettings {
                bullets_per_shot: 1,
                bullet_speed: BULLET_SPEED,
            },
        }
    }
}

impl FireSettings {
    pub const MIN_BULLETS_PER_SHOT: u32 = 1;
    pub const MAX_BULLETS_PER_SHOT: u32 = 9;
    pub const BULLET_SPEED_STEP: f32 = 40.0;
    pub const MIN_BULLET_SPEED: f32 = 80.0;
    pub const MAX_BULLET_SPEED: f32 = 900.0;

    pub fn adjust_bullets_per_shot(&mut self, team: crate::components::Team, delta: i32) {
        let target = self.team_settings_mut(team);
        let next = target.bullets_per_shot as i32 + delta;
        target.bullets_per_shot = next.clamp(
            Self::MIN_BULLETS_PER_SHOT as i32,
            Self::MAX_BULLETS_PER_SHOT as i32,
        ) as u32;
    }
    pub fn adjust_bullet_speed(&mut self, team: crate::components::Team, delta_steps: i32) {
        let target = self.team_settings_mut(team);
        let next = target.bullet_speed + delta_steps as f32 * Self::BULLET_SPEED_STEP;
        target.bullet_speed = next.clamp(Self::MIN_BULLET_SPEED, Self::MAX_BULLET_SPEED);
    }

    pub fn team_settings(&self, team: crate::components::Team) -> TeamFireSettings {
        match team {
            crate::components::Team::Red => self.red,
            crate::components::Team::Blue => self.blue,
        }
    }

    fn team_settings_mut(&mut self, team: crate::components::Team) -> &mut TeamFireSettings {
        match team {
            crate::components::Team::Red => &mut self.red,
            crate::components::Team::Blue => &mut self.blue,
        }
    }
}
