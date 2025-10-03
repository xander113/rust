// src/ui.rs

use bevy::prelude::*;
use crate::types::{WorldState, LoadModelEvent};

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, setup_ui)
            .add_systems(Update, (update_stats_display, handle_ui_interactions, update_instructions));
    }
}

#[derive(Component)]
struct StatsDisplay;

#[derive(Component)]
struct Instructions;

#[derive(Component)]
struct LoadButton;

#[derive(Component)]
struct BrowseButton;

fn setup_ui(mut commands: Commands) {
    commands.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::SpaceBetween,
        padding: UiRect::all(Val::Px(10.0)),
        ..default()
    }).with_children(|parent| {
        parent.spawn((
            Text::new("Genitel Client\nLoading..."),
            TextFont { font_size: 20.0, ..default() },
            TextColor(Color::WHITE),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                left: Val::Px(10.0),
                ..default()
            },
            StatsDisplay,
        ));
        
        parent.spawn((
            Text::new("Controls:\nWASD - Move Player\nSpace - Jump\nShift - Sprint\nRight Mouse - Rotate Camera\nScroll - Zoom\nRight Shift - Lock/Unlock Camera\nESC - Quit"),
            TextFont { font_size: 16.0, ..default() },
            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.8)),
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(10.0),
                left: Val::Px(10.0),
                ..default()
            },
            Instructions,
        ));
        
        parent.spawn((
            Button,
            Node {
                width: Val::Px(150.0),
                height: Val::Px(40.0),
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                right: Val::Px(170.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.3, 0.5)),
            LoadButton,
        )).with_children(|button| {
            button.spawn((
                Text::new("Reload Model"),
                TextFont { font_size: 18.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });
        
        parent.spawn((
            Button,
            Node {
                width: Val::Px(150.0),
                height: Val::Px(40.0),
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                right: Val::Px(10.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.3, 0.5, 0.3)),
            BrowseButton,
        )).with_children(|button| {
            button.spawn((
                Text::new("Browse..."),
                TextFont { font_size: 18.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });
    });
}

fn update_stats_display(
    world_state: Res<WorldState>,
    mut query: Query<&mut Text, With<StatsDisplay>>,
) {
    let Ok(mut text) = query.get_single_mut() else { return };
    
    if world_state.model_loaded {
        **text = format!("Genitel Client - Roblox Player\nParts: {}\nSpawn Points: {}", 
            world_state.parts_count, world_state.spawn_points.len());
    } else {
        **text = "Genitel Client\nWaiting for model...".to_string();
    }
}

fn handle_ui_interactions(
    mut load_interaction: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<LoadButton>)>,
    mut browse_interaction: Query<(&Interaction, &mut BackgroundColor), (Changed<Interaction>, With<BrowseButton>, Without<LoadButton>)>,
    mut load_events: EventWriter<LoadModelEvent>,
) {
    for (interaction, mut color) in &mut load_interaction {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.1, 0.2, 0.3));
                info!("Reload button pressed");
                let paths = vec!["assets/models/world.rbxm", "world.rbxm", "test.rbxm"];
                for path in paths {
                    if std::path::Path::new(path).exists() {
                        info!("Reloading model from: {}", path);
                        load_events.send(LoadModelEvent { path: path.into() });
                        break;
                    }
                }
            }
            Interaction::Hovered => { *color = BackgroundColor(Color::srgb(0.3, 0.4, 0.6)); }
            Interaction::None => { *color = BackgroundColor(Color::srgb(0.2, 0.3, 0.5)); }
        }
    }
    
    for (interaction, mut color) in &mut browse_interaction {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.2, 0.3, 0.2));
                info!("Browse button pressed");
                
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Roblox Models", &["rbxm", "rbxl"])
                    .add_filter("All Files", &["*"])
                    .pick_file()
                {
                    info!("Selected file: {:?}", path);
                    load_events.send(LoadModelEvent { path });
                }
            }
            Interaction::Hovered => { *color = BackgroundColor(Color::srgb(0.4, 0.6, 0.4)); }
            Interaction::None => { *color = BackgroundColor(Color::srgb(0.3, 0.5, 0.3)); }
        }
    }
}

fn update_instructions(keyboard: Res<ButtonInput<KeyCode>>, mut exit: EventWriter<bevy::app::AppExit>) {
    if keyboard.just_pressed(KeyCode::Escape) {
        exit.send(bevy::app::AppExit::Success);
    }
}