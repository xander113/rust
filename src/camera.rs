// src/camera.rs

use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;
use bevy::window::CursorGrabMode;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<CameraSettings>()
            .add_systems(Startup, setup_camera)
            .add_systems(Update, (
                toggle_camera_mode,
                camera_rotation,
                camera_zoom,
            ));
    }
}

#[derive(Resource)]
pub struct CameraSettings {
    pub sensitivity: f32,
    pub zoom_speed: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub locked: bool,
}

impl Default for CameraSettings {
    fn default() -> Self {
        Self {
            sensitivity: 0.005,
            zoom_speed: 2.0,
            min_distance: 5.0,
            max_distance: 100.0,
            locked: false,
        }
    }
}

#[derive(Component)]
pub struct MainCamera {
    pub target: Vec3,
    pub distance: f32,
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for MainCamera {
    fn default() -> Self {
        Self {
            target: Vec3::ZERO,
            distance: 20.0,
            yaw: 0.0,
            pitch: -0.5,
        }
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 15.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
        MainCamera::default(),
    ));
}

fn toggle_camera_mode(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<CameraSettings>,
    mut windows: Query<&mut Window>,
) {
    if keyboard.just_pressed(KeyCode::ShiftRight) {
        settings.locked = !settings.locked;
        
        if let Ok(mut window) = windows.get_single_mut() {
            if settings.locked {
                window.cursor_options.grab_mode = CursorGrabMode::Locked;
                window.cursor_options.visible = false;
            } else {
                window.cursor_options.grab_mode = CursorGrabMode::None;
                window.cursor_options.visible = true;
            }
        }
    }
}

fn camera_rotation(
    mut mouse_motion: EventReader<MouseMotion>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    settings: Res<CameraSettings>,
    mut camera_query: Query<(&mut Transform, &mut MainCamera)>,
) {
    if !mouse_button.pressed(MouseButton::Right) && !settings.locked {
        return;
    }
    
    let Ok((mut transform, mut camera)) = camera_query.get_single_mut() else {
        return;
    };
    
    let mut delta = Vec2::ZERO;
    for motion in mouse_motion.read() {
        delta += motion.delta;
    }
    
    if delta.length_squared() > 0.0 {
        camera.yaw -= delta.x * settings.sensitivity;
        camera.pitch -= delta.y * settings.sensitivity;
        
        // Clamp pitch to prevent flipping
        camera.pitch = camera.pitch.clamp(-std::f32::consts::PI / 2.0 + 0.1, std::f32::consts::PI / 2.0 - 0.1);
        
        update_camera_transform(&mut transform, &camera);
    }
}

fn camera_zoom(
    mut mouse_wheel: EventReader<bevy::input::mouse::MouseWheel>,
    settings: Res<CameraSettings>,
    mut camera_query: Query<(&mut Transform, &mut MainCamera)>,
) {
    let Ok((mut transform, mut camera)) = camera_query.get_single_mut() else {
        return;
    };
    
    for event in mouse_wheel.read() {
        camera.distance -= event.y * settings.zoom_speed;
        camera.distance = camera.distance.clamp(settings.min_distance, settings.max_distance);
        
        update_camera_transform(&mut transform, &camera);
    }
}

fn update_camera_transform(transform: &mut Transform, camera: &MainCamera) {
    let yaw_quat = Quat::from_rotation_y(camera.yaw);
    let pitch_quat = Quat::from_rotation_x(camera.pitch);
    let rotation = yaw_quat * pitch_quat;
    
    let offset = rotation * Vec3::new(0.0, 0.0, camera.distance);
    transform.translation = camera.target + offset;
    transform.look_at(camera.target, Vec3::Y);
}

pub fn set_camera_target(target: Vec3, camera_query: &mut Query<&mut MainCamera>) {
    if let Ok(mut camera) = camera_query.get_single_mut() {
        camera.target = target;
    }
}