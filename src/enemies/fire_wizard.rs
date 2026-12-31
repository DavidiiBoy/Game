use crate::components::*;
use crate::config::*;
use bevy::prelude::*;

pub struct FireWizardPlugin;
impl Plugin for FireWizardPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(FireWizardSpawnCooldown { time: 0.0 });
        app.add_systems(Update, (spawn_enemy, move_enemies));
    }
}

#[derive(Resource)]
struct FireWizardSpawnCooldown {
    time: f32,
}

fn spawn_enemy(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut cooldown: ResMut<FireWizardSpawnCooldown>,
    time: Res<Time>,
    player: Single<&Transform, With<Player>>,
) {
    cooldown.time += time.delta_secs();
    if cooldown.time >= FIRE_WIZARD_SPAWN_COOLDOWN {
        cooldown.time = 0.0;
        commands.spawn((
            FireWizard::new(Vec2::new(35.0, 35.0),20.0),
            Sprite::from_image(asset_server.load("assets\\enemies\\fire_wizard.png")),
            Transform::from_translation(Vec3::new(
                player.translation.x - 500.0,
                player.translation.y,
                player.translation.z,
            ))
            .with_scale(Vec3::new(2.0, 2.0, 2.0)),
        ));
    }
}

fn move_enemies(
    walls: Query<(&Transform, &Wall)>,
    mut enemies: Query<(&mut Transform, &FireWizard), Without<Wall>>,
    time: Res<Time>,
    player: Single<&Transform, (Without<FireWizard>, With<Player>)>,
) {
    let player_position = player.translation.truncate();

    for (mut enemy_transform, fire_wizard) in &mut enemies {
        if fire_wizard.health <= 0.0 {
            continue;
        }

        let enemy_position = enemy_transform.translation.truncate();
        let direction = (player_position - enemy_position).normalize_or_zero();
        let speed = FIRE_WIZARD_SPEED * time.delta_secs();

        let candidates = [
            direction * speed,
            Vec2::new(direction.x * speed, 0.0),
            Vec2::new(0.0, direction.y * speed),
            Vec2::new(direction.y * speed, -direction.x * speed),
            Vec2::new(-direction.y * speed, direction.x * speed),
        ];

        for movement in candidates {
            let mut next = *enemy_transform;
            next.translation.x += movement.x;
            next.translation.y += movement.y;

            if !collision((&next, &fire_wizard.hitbox), &walls) {
                enemy_transform.translation = next.translation;
                break;
            }
        }
    }
}
