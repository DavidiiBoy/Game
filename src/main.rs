use bevy::prelude::*;

mod player;
mod enemies;
mod config;
mod components;

use crate::player::*;
use crate::config::*;
use crate::components::*;
use crate::enemies::*;

pub fn main() {
    App::new()
    .insert_resource(ClearColor(Color::srgb_u8(201, 58, 0)))
    .add_plugins((DefaultPlugins, PlayerPlugin, SetupPlugin, EnemyPlugin))
    .run();
}

pub struct SetupPlugin;
impl Plugin for SetupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (background_music, setup_camera));
        app.add_systems(Update, update_camera);
    }
}

pub fn background_music(
    mut commands: Commands,
    asset_server: Res<AssetServer>
) {
    commands.spawn((
        AudioPlayer::new(asset_server.load("sounds/background.mp3")),
        PlaybackSettings::LOOP
    ));
}

pub fn setup_camera(
    mut commands: Commands
) {
    commands.spawn(Camera2d);
}

pub fn update_camera(
    mut camera: Single<&mut Transform, With<Camera2d>>,
    player: Single<&Transform, (With<Player>, Without<Camera2d>)>,
    time: Res<Time>
) {
    let Vec3{x, y, ..} = player.translation;
    let direction = Vec3::new(x, y, camera.translation.z);
    camera.translation.smooth_nudge(&direction, CAMERA_FOLLOW_SPEED, time.delta_secs());
}

