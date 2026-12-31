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

#[derive(Component)]
pub struct Enemy;

impl Default for Enemy {
    fn default() -> Self {
        Enemy
    }
}

#[derive(Component)]
#[require(Enemy)]
pub struct FireWizard {
    pub hitbox: Vec2,
    pub health: f32,
}



pub fn custom_collision(obj1: (&Transform, &Vec2), obj2: (&Transform, &Vec2)) -> bool {
    let distance = (obj1.0.translation - obj2.0.translation).truncate().abs();
    distance.x < (obj1.1.x + obj2.1.x) / 2.0 && distance.y < (obj1.1.y + obj2.1.y) / 2.0
}

pub fn collision(
    obj: (&Transform, &Vec2),
    walls: &Query<(&Transform, &Wall)>
) -> bool {
    for wall in walls {
        if custom_collision(obj, (&wall.0, &wall.1.hitbox)) {
            return true
        }
    }
    false
}
