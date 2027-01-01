use bevy::camera::Viewport;
use bevy::prelude::*;

mod player;
mod enemies;
mod config;
mod components;
mod levels;

use crate::player::*;
use crate::config::*;
use crate::components::*;
use crate::enemies::*;
use crate::levels::*;

pub fn main() {
    App::new()
    .insert_resource(ClearColor(Color::srgb_u8(201, 58, 0)))
    .add_plugins((DefaultPlugins, PlayerPlugin, SetupPlugin, EnemyPlugin, LevelPlugin))
    .run();
}

pub struct SetupPlugin;
impl Plugin for SetupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (background_music, setup_camera, setup_minimap, zoom).chain());
        app.add_systems(Update, update_cameras);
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
    commands.spawn((
        MainCamera,
        Camera {
            order: 0,
            ..default()
        },
    ));
}

pub fn update_cameras(
    mut mini_camera: Single<&mut Transform, (With<MiniMap>, Without<Player>)>,
    mut main_camera: Single<&mut Transform, (With<MainCamera>, Without<MiniMap>)>,
    player: Single<&Transform, (With<Player>, Without<MainCamera>)>,
    time: Res<Time>
) {
    let Vec3 { x, y, .. } = player.translation;

    let mini_direction = Vec3::new(x, y, mini_camera.translation.z);
    mini_camera.translation.smooth_nudge(&mini_direction, CAMERA_FOLLOW_SPEED, time.delta_secs());

    let main_direction = Vec3::new(x, y, main_camera.translation.z);
    main_camera.translation.smooth_nudge(&main_direction, CAMERA_FOLLOW_SPEED, time.delta_secs());
}

pub fn setup_minimap(
    mut commands: Commands,
) {
    let minimap_camera = commands.spawn((
        MiniMap,
        Camera {
            order: 1,
            viewport: Some(Viewport {
                physical_position: UVec2::new(0, 0),
                physical_size: UVec2::new(400, 300),
                ..default()
            }),
            ..default()
        }
    )).id();

    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: px(0),
            right: px(0),
            width: px(405),
            height: px(305),
            border: px(2).into(),
            ..default()
        },
        UiTargetCamera(minimap_camera),
        BorderColor::all(Color::BLACK),
    ));
}

pub fn zoom(
    mut projection1: Single<&mut Projection, With<MiniMap>>,
    mut projection2: Single<&mut Projection, (Without<MiniMap>, With<MainCamera>)>
) {
    let Projection::Orthographic(orthographic) = projection1.as_mut() else {
        return;
    };
    orthographic.scale += 4.0;
    let Projection::Orthographic(orthographic) = projection2.as_mut() else {
        return;
    };
    orthographic.scale -= 0.5;
}
