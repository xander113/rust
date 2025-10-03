// src/player.rs

use bevy::prelude::*;
use avian3d::prelude::*;
use crate::types::WorldState;
use crate::camera::MainCamera;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<PlayerSettings>()
            .add_systems(Update, spawn_player_when_world_ready)
            .add_systems(Update, player_movement)
            .add_systems(Update, player_jump)
            .add_systems(Update, update_camera_target);
    }
}

#[derive(Resource)]
pub struct PlayerSettings {
    pub walk_speed: f32,
    pub run_speed: f32,
    pub jump_force: f32,
}

impl Default for PlayerSettings {
    fn default() -> Self {
        Self {
            walk_speed: 16.0,
            run_speed: 24.0,
            jump_force: 5.0,
        }
    }
}

#[derive(Component)]
pub struct Player {
    pub grounded: bool,
}

fn spawn_player_when_world_ready(
    world_state: Res<WorldState>,
    player_query: Query<Entity, With<Player>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !player_query.is_empty() || !world_state.model_loaded {
        return;
    }
    
    let spawn_pos = if !world_state.spawn_points.is_empty() {
        world_state.spawn_points[0]
    } else {
        Vec3::new(0.0, 20.0, 0.0)
    };
    
    info!("Spawning player at: {:?}", spawn_pos);
    
    let player_height = 5.0;
    let player_radius = 1.5;
    
    let player_entity = commands.spawn((
        Mesh3d(meshes.add(Capsule3d::new(player_radius, player_height))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.5, 0.8),
            metallic: 0.0,
            perceptual_roughness: 0.8,
            ..default()
        })),
        Transform::from_translation(spawn_pos),
        Player { grounded: false },
    )).id();
    
    commands.entity(player_entity).insert(RigidBody::Dynamic);
    commands.entity(player_entity).insert(Collider::capsule(player_height, player_radius));
    commands.entity(player_entity).insert(Mass(10.0));
    commands.entity(player_entity).insert(LockedAxes::ROTATION_LOCKED);
    commands.entity(player_entity).insert(Friction::new(0.5));
    commands.entity(player_entity).insert(Restitution::new(0.0));
    commands.entity(player_entity).insert(LinearVelocity::default());
}

fn player_movement(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    settings: Res<PlayerSettings>,
    camera_query: Query<&MainCamera>,
    mut player_query: Query<&mut Transform, With<Player>>,
) {
    let Ok(camera) = camera_query.get_single() else {
        return;
    };
    
    let Ok(mut player_transform) = player_query.get_single_mut() else {
        return;
    };
    
    let forward = Vec3::new(camera.yaw.cos(), 0.0, camera.yaw.sin());
    let right = Vec3::new(-camera.yaw.sin(), 0.0, camera.yaw.cos());
    
    let mut movement = Vec3::ZERO;
    
    if keyboard.pressed(KeyCode::KeyW) {
        movement += forward;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        movement -= forward;
    }
    if keyboard.pressed(KeyCode::KeyA) {
        movement -= right;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        movement += right;
    }
    
    if movement.length_squared() > 0.0 {
        movement = movement.normalize();
        
        let speed = if keyboard.pressed(KeyCode::ShiftLeft) {
            settings.run_speed
        } else {
            settings.walk_speed
        };
        
        player_transform.translation += movement * speed * time.delta_secs();
    }
}

fn player_jump(
    keyboard: Res<ButtonInput<KeyCode>>,
    settings: Res<PlayerSettings>,
    mut player_query: Query<&mut Transform, With<Player>>,
) {
    let Ok(mut transform) = player_query.get_single_mut() else {
        return;
    };
    
    if keyboard.just_pressed(KeyCode::Space) {
        transform.translation.y += settings.jump_force;
    }
}

fn update_camera_target(
    player_query: Query<&Transform, With<Player>>,
    mut camera_query: Query<&mut MainCamera>,
) {
    let Ok(player_transform) = player_query.get_single() else {
        return;
    };
    
    let Ok(mut camera) = camera_query.get_single_mut() else {
        return;
    };
    
    camera.target = player_transform.translation + Vec3::new(0.0, 2.5, 0.0);
}