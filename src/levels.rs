use bevy::prelude::*;
pub mod level1;

use level1::*;

pub struct LevelPlugin;
impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Level1);
    }
}
