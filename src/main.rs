use bevy::camera::Viewport;
use bevy::color::palettes::tailwind::RED_950;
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
    .add_systems(Startup, wall_test)
    .run();
}

pub fn wall_test(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>
) {
    commands.spawn((
        Wall::new(Vec2::new(100.0, 500.0)),
        Mesh2d(meshes.add(Rectangle::new(100.0, 500.0))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(RED_950))),
        Transform::from_translation(Vec3::new(-200.0, 0.0, 0.0))
    ));
}

pub struct SetupPlugin;
impl Plugin for SetupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (background_music, setup_camera, setup_minimap, zoom_minimap).chain());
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
            border: px(4).into(),
            ..default()
        },
        UiTargetCamera(minimap_camera),
        BorderColor::all(Color::BLACK),
    ));
}

pub fn zoom_minimap(
    mut projection: Single<&mut Projection, With<MiniMap>>
) {
    let Projection::Orthographic(orthographic) = projection.as_mut() else {
        return;
    };
    orthographic.scale += 6.0;
}
