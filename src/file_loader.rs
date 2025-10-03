// src/file_loader.rs

use bevy::prelude::*;
use rbx_binary::from_reader;
use rbx_dom_weak::WeakDom;
use std::fs::File;
use std::io::BufReader;
use crate::types::{LoadModelEvent, LoadedModel, WorldState};

pub struct FileLoaderPlugin;

impl Plugin for FileLoaderPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_event::<LoadModelEvent>()
            .add_systems(Startup, setup_file_loader)
            .add_systems(Update, handle_load_model_events);
    }
}

fn setup_file_loader(mut commands: Commands, mut load_events: EventWriter<LoadModelEvent>) {
    info!("File loader initialized");
    
    let default_paths = vec![
        "assets/models/world.rbxm",
        "world.rbxm",
        "test.rbxm",
    ];
    
    for path in default_paths {
        if std::path::Path::new(path).exists() {
            info!("Found default model at: {}", path);
            load_events.send(LoadModelEvent {
                path: path.into(),
            });
            break;
        }
    }
}

fn handle_load_model_events(
    mut events: EventReader<LoadModelEvent>,
    mut commands: Commands,
    mut world_state: ResMut<WorldState>,
) {
    for event in events.read() {
        info!("Loading model from: {:?}", event.path);
        
        // Reset world state for new model
        world_state.model_loaded = false;
        world_state.parts_count = 0;
        world_state.spawn_points.clear();
        
        match load_rbxm_file(&event.path) {
            Ok(tree) => {
                let instance_count = tree.root().children().len();
                info!("Successfully loaded model with {} root instances", instance_count);
                commands.insert_resource(LoadedModel {
                    path: event.path.clone(),
                    tree,
                });
            }
            Err(e) => {
                error!("Failed to load model: {}", e);
            }
        }
    }
}

fn load_rbxm_file(path: &std::path::Path) -> Result<WeakDom, anyhow::Error> {
    info!("Opening file: {:?}", path);
    let file = File::open(path)?;
    info!("File opened successfully, size: {} bytes", file.metadata()?.len());
    let reader = BufReader::new(file);
    info!("Starting deserialization...");
    let tree = from_reader(reader)?;
    info!("Deserialization complete!");
    Ok(tree)
}

pub fn load_model(path: impl Into<std::path::PathBuf>) -> Result<WeakDom, anyhow::Error> {
    let path = path.into();
    load_rbxm_file(&path)
}