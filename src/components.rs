use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Team {
    Red,
    Blue,
}

#[derive(Component)]
pub struct Tile {
    pub team: Team,
}

#[derive(Component)]
pub struct Bullet {
    pub velocity: Vec2,
    pub team: Team,
}

#[derive(Component)]
pub struct BulletCountText;

#[derive(Clone, Copy)]
pub enum SettingKind {
    BulletsPerShot,
    BulletSpeed,
}

#[derive(Clone, Copy)]
pub enum SettingDelta {
    BulletsPerShot(i32),
    BulletSpeedSteps(i32),
}

#[derive(Component)]
pub struct SettingValueText {
    pub kind: SettingKind,
    pub team: Team,
}

#[derive(Component)]
pub struct SettingAdjustButton {
    pub delta: SettingDelta,
    pub team: Team,
}

#[derive(Component)]
pub struct TileFragment {
    pub velocity: Vec2,
    pub lifetime: f32,
    pub max_lifetime: f32,
}

#[derive(Component)]
pub struct MainCamera;
