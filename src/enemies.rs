use bevy::prelude::*;
pub mod fire_wizard;

use fire_wizard::*;

pub struct EnemyPlugin;
impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FireWizardPlugin);
    }
}
