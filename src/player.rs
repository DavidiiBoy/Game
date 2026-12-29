use bevy::prelude::*;
#[path = "components.rs"]
mod components;
use components::*;

pub struct PlayerPlugin;
impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player);
    }
}

pub fn setup_player(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands.spawn((
        Player {hitbox: Vec2::new(50.0, 50.0), health: 100.0, equipped_weapon: Weapon {durability: f32::INFINITY, damage: 7.0, name: "fists"}},
        Sprite::from_image(asset_server.load("assets/enemies/fire_wizard.png")), //TODO
        Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)),
    ));
}

pub fn move_player(
    mut player: Single<(&mut Transform, &Player)>
) {}
