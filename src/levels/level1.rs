use crate::components::*;
use bevy::color::palettes::tailwind::RED_950;
use bevy::prelude::*;

pub struct Level1;
impl Plugin for Level1 {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, wall_test);
    }
}

fn wall_test(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Wall::new(Vec2::new(100.0, 500.0)),
        Mesh2d(meshes.add(Rectangle::new(100.0, 500.0))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(RED_950))),
        Transform::from_translation(Vec3::new(-200.0, 0.0, 0.0)),
    ));
}
