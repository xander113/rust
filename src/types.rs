// src/types.rs

use bevy::prelude::*;
use std::path::PathBuf;

#[derive(Resource, Debug)]
pub struct LoadedModel {
    pub path: PathBuf,
    pub tree: rbx_dom_weak::WeakDom,
}

#[derive(Event, Debug, Clone)]
pub struct LoadModelEvent {
    pub path: PathBuf,
}

#[derive(Component, Debug, Clone)]
pub struct RobloxInstance {
    pub referent: rbx_dom_weak::types::Ref,
    pub class_name: String,
    pub name: String,
}

#[derive(Component, Debug, Clone)]
pub struct RobloxPart {
    pub size: Vec3,
    pub brick_color: Color,
    pub material: RobloxMaterial,
    pub transparency: f32,
    pub reflectance: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RobloxMaterial {
    Plastic,
    Wood,
    Slate,
    Concrete,
    CorrodedMetal,
    DiamondPlate,
    Foil,
    Grass,
    Ice,
    Marble,
    Granite,
    Brick,
    Pebble,
    Sand,
    Fabric,
    SmoothPlastic,
    Metal,
    WoodPlanks,
    Cobblestone,
    Air,
    Water,
    Rock,
    Glacier,
    Snow,
    Sandstone,
    Mud,
    Basalt,
    Ground,
    CrackedLava,
    Neon,
    Glass,
    ForceField,
}

impl Default for RobloxMaterial {
    fn default() -> Self {
        Self::Plastic
    }
}

impl RobloxMaterial {
    pub fn from_enum_value(value: u32) -> Self {
        match value {
            256 => Self::Plastic,
            512 => Self::Wood,
            800 => Self::Slate,
            816 => Self::Concrete,
            1040 => Self::CorrodedMetal,
            1056 => Self::DiamondPlate,
            1072 => Self::Foil,
            1280 => Self::Grass,
            1536 => Self::Ice,
            784 => Self::Marble,
            832 => Self::Granite,
            848 => Self::Brick,
            864 => Self::Pebble,
            1296 => Self::Sand,
            1312 => Self::Fabric,
            272 => Self::SmoothPlastic,
            1088 => Self::Metal,
            528 => Self::WoodPlanks,
            880 => Self::Cobblestone,
            1792 => Self::Neon,
            1568 => Self::Glass,
            1584 => Self::ForceField,
            _ => Self::Plastic,
        }
    }

    pub fn to_pbr_properties(&self) -> PbrProperties {
        match self {
            Self::Plastic | Self::SmoothPlastic => PbrProperties {
                base_color: Color::srgb(0.9, 0.9, 0.9),
                metallic: 0.0,
                perceptual_roughness: 0.8,
            },
            Self::Metal => PbrProperties {
                base_color: Color::srgb(0.7, 0.7, 0.7),
                metallic: 0.9,
                perceptual_roughness: 0.3,
            },
            Self::Wood | Self::WoodPlanks => PbrProperties {
                base_color: Color::srgb(0.6, 0.4, 0.2),
                metallic: 0.0,
                perceptual_roughness: 0.9,
            },
            Self::Grass => PbrProperties {
                base_color: Color::srgb(0.2, 0.6, 0.2),
                metallic: 0.0,
                perceptual_roughness: 0.95,
            },
            Self::Glass => PbrProperties {
                base_color: Color::srgba(0.8, 0.9, 1.0, 0.3),
                metallic: 0.0,
                perceptual_roughness: 0.1,
            },
            Self::Neon => PbrProperties {
                base_color: Color::srgb(1.0, 1.0, 1.0),
                metallic: 0.0,
                perceptual_roughness: 0.0,
            },
            Self::Concrete => PbrProperties {
                base_color: Color::srgb(0.5, 0.5, 0.5),
                metallic: 0.0,
                perceptual_roughness: 0.85,
            },
            Self::Brick => PbrProperties {
                base_color: Color::srgb(0.7, 0.3, 0.2),
                metallic: 0.0,
                perceptual_roughness: 0.9,
            },
            _ => PbrProperties {
                base_color: Color::srgb(0.8, 0.8, 0.8),
                metallic: 0.0,
                perceptual_roughness: 0.7,
            },
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PbrProperties {
    pub base_color: Color,
    pub metallic: f32,
    pub perceptual_roughness: f32,
}

#[derive(Component, Debug, Clone)]
pub struct SpawnLocation {
    pub enabled: bool,
    pub duration: f32,
}

#[derive(Component, Debug, Clone)]
pub struct RobloxCamera {
    pub field_of_view: f32,
}

#[derive(Resource, Debug, Default)]
pub struct WorldState {
    pub model_loaded: bool,
    pub spawn_points: Vec<Vec3>,
    pub parts_count: usize,
}