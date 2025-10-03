// src/main.rs

use bevy::prelude::*;
use genitel_client::*;

fn main() {
    tracing_subscriber::fmt()
        .with_target(false)
        .with_level(true)
        .init();

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Genitel Client - Roblox-like Game Client".to_string(),
                resolution: (1280.0, 720.0).into(),
                present_mode: bevy::window::PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_plugins(avian3d::PhysicsPlugins::default())
        .add_plugins(file_loader::FileLoaderPlugin)
        .add_plugins(world_builder::WorldBuilderPlugin)
        .add_plugins(camera::CameraPlugin)
        .add_plugins(player::PlayerPlugin)
        .add_plugins(ui::UiPlugin)
        .run();
}