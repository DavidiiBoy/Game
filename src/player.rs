use crate::components::*;
use crate::config::*;
use bevy::prelude::*;

pub struct PlayerPlugin;
impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_player);
        app.add_systems(Update, (move_player, update_player));
    }
}

pub fn setup_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Player::new(
            Vec2::new(65.0, 65.0),
            100.0,
            Weapon::new(f32::INFINITY, 7.0, "fists"),
            0,
        ),
        Sprite::from_image(asset_server.load("assets\\player\\player0.png")),
        Transform::from_translation(Vec3::new(0.0, 0.0, 0.0)).with_scale(Vec3::new(1.0, 1.0, 1.0)),
    ));
}

pub fn move_player(
    walls: Query<(&Transform, &Wall)>,
    mut player: Single<(&mut Transform, &Player), Without<Wall>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let mut sprint = 1.0;
    if keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight) {
        sprint = PLAYER_SPRINTING_MULTIPLIER;
    }

    let mut direction = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }

    let movement = direction.normalize_or_zero() * PLAYER_SPEED * sprint * time.delta_secs();

    let mut next = *player.0;
    next.translation.x += movement.x;
    if !collision((&next, &player.1.hitbox), &walls) {
        player.0.translation.x = next.translation.x;
    }

    let mut next = *player.0;
    next.translation.y += movement.y;
    if !collision((&next, &player.1.hitbox), &walls) {
        player.0.translation.y = next.translation.y;
    }
}

pub fn update_player(
    asset_server: Res<AssetServer>,
    mut player: Single<(&mut Sprite, &mut Player)>,
) {
    let mut new_index = player.1.sprite_index + 1;
    if new_index > 1 {
        new_index = 0;
    }
    player.1.sprite_index = new_index;
    let path = format!("assets\\player\\player{}.png", new_index);
    player.0.image = asset_server.load(path);
}
