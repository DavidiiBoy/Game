use bevy::prelude::*;

#[derive(Component)]
pub struct Weapon {
    pub durability: f32,
    pub damage: f32,
    pub name: &'static str,
}

#[derive(Component)]
pub struct Player {
    pub hitbox: Vec2,
    pub health: f32,
    pub equipped_weapon: Weapon,
}

#[derive(Component)]
pub struct Wall {
    pub hitbox: Vec2,
}