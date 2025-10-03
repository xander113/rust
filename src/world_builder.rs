// src/world_builder.rs

use bevy::prelude::*;
use rbx_dom_weak::types::Variant;
use avian3d::prelude::*;
use crate::types::*;

pub struct WorldBuilderPlugin;

impl Plugin for WorldBuilderPlugin {
    fn build(&self, app: &mut App) {
        app
            .init_resource::<WorldState>()
            .add_systems(Update, build_world_from_model.run_if(resource_exists::<LoadedModel>));
    }
}

fn build_world_from_model(
    mut commands: Commands,
    model: Res<LoadedModel>,
    mut world_state: ResMut<WorldState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if world_state.model_loaded {
        return;
    }
    
    info!("Building world from loaded model...");
    info!("Model path: {:?}", model.path);
    
    let tree = &model.tree;
    let root_ref = tree.root_ref();
    
    info!("Root instance: {:?}", tree.root().name);
    info!("Root children count: {}", tree.root().children().len());
    
    world_state.spawn_points.clear();
    world_state.parts_count = 0;
    
    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(50.0, 100.0, 50.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    
    commands.insert_resource(AmbientLight {
        color: Color::srgb(0.7, 0.7, 0.8),
        brightness: 200.0,
    });
    
    traverse_and_build(
        tree,
        root_ref,
        &mut commands,
        &mut meshes,
        &mut materials,
        &mut world_state,
    );
    
    info!("World built with {} parts and {} spawn points", 
        world_state.parts_count, 
        world_state.spawn_points.len()
    );
    
    world_state.model_loaded = true;
}

fn traverse_and_build(
    tree: &rbx_dom_weak::WeakDom,
    current_ref: rbx_dom_weak::types::Ref,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    world_state: &mut ResMut<WorldState>,
) {
    let Some(instance) = tree.get_by_ref(current_ref) else {
        return;
    };
    
    let class_name = &instance.class;
    
    match class_name.as_str() {
        "Part" | "MeshPart" | "WedgePart" | "CornerWedgePart" => {
            build_part(instance, commands, meshes, materials, world_state);
        }
        "SpawnLocation" => {
            build_spawn_location(instance, commands, meshes, materials, world_state);
        }
        "Model" | "Folder" | "Workspace" => {}
        _ => {
            debug!("Skipping unknown instance type: {} ({})", class_name, instance.name);
        }
    }
    
    for child_ref in instance.children() {
        traverse_and_build(tree, *child_ref, commands, meshes, materials, world_state);
    }
}

fn build_part(
    instance: &rbx_dom_weak::Instance,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    world_state: &mut ResMut<WorldState>,
) {
    let size = get_vector3(&instance.properties, "Size").unwrap_or(Vec3::new(4.0, 1.0, 2.0));
    let cframe = get_cframe(&instance.properties, "CFrame").unwrap_or_else(|| {
        rbx_dom_weak::types::CFrame::new(
            rbx_dom_weak::types::Vector3::new(0.0, 0.0, 0.0),
            rbx_dom_weak::types::Matrix3::identity(),
        )
    });
    let brick_color = get_brick_color(&instance.properties, "BrickColor");
    let transparency = get_f32(&instance.properties, "Transparency").unwrap_or(0.0);
    let reflectance = get_f32(&instance.properties, "Reflectance").unwrap_or(0.0);
    let material = get_material(&instance.properties, "Material");
    let anchored = get_bool(&instance.properties, "Anchored").unwrap_or(true);
    
    let transform = cframe_to_transform(cframe, size);
    
    let pbr_props = material.to_pbr_properties();
    let mut final_color = pbr_props.base_color;
    
    if let Some(bc) = brick_color {
        final_color = bc;
    }
    
    if transparency > 0.0 {
        let [r, g, b, _] = final_color.to_srgba().to_f32_array();
        final_color = Color::srgba(r, g, b, 1.0 - transparency);
    }
    
    let mesh = Mesh::from(Cuboid::new(size.x, size.y, size.z));
    
    let material_handle = materials.add(StandardMaterial {
        base_color: final_color,
        metallic: pbr_props.metallic,
        perceptual_roughness: pbr_props.perceptual_roughness,
        reflectance: reflectance,
        alpha_mode: if transparency > 0.0 {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        },
        ..default()
    });
    
    let mut entity_commands = commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(material_handle),
        transform,
        RobloxInstance {
            referent: instance.referent(),
            class_name: instance.class.clone(),
            name: instance.name.clone(),
        },
        RobloxPart {
            size,
            brick_color: brick_color.unwrap_or(Color::WHITE),
            material,
            transparency,
            reflectance,
        },
    ));
    
    if anchored {
        entity_commands.insert(RigidBody::Static);
        entity_commands.insert(Collider::cuboid(size.x, size.y, size.z));
    } else {
        entity_commands.insert(RigidBody::Dynamic);
        entity_commands.insert(Collider::cuboid(size.x, size.y, size.z));
        entity_commands.insert(Mass(1.0));
    }
    
    world_state.parts_count += 1;
}

fn build_spawn_location(
    instance: &rbx_dom_weak::Instance,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    world_state: &mut ResMut<WorldState>,
) {
    build_part(instance, commands, meshes, materials, world_state);
    
    let cframe = get_cframe(&instance.properties, "CFrame").unwrap_or_else(|| {
        rbx_dom_weak::types::CFrame::new(
            rbx_dom_weak::types::Vector3::new(0.0, 0.0, 0.0),
            rbx_dom_weak::types::Matrix3::identity(),
        )
    });
    let size = get_vector3(&instance.properties, "Size").unwrap_or(Vec3::new(4.0, 1.0, 2.0));
    let transform = cframe_to_transform(cframe, size);
    
    world_state.spawn_points.push(transform.translation + Vec3::new(0.0, size.y / 2.0 + 5.0, 0.0));
}

fn get_vector3(props: &std::collections::HashMap<String, Variant>, key: &str) -> Option<Vec3> {
    match props.get(key)? {
        Variant::Vector3(v) => Some(Vec3::new(v.x, v.y, v.z)),
        _ => None,
    }
}

fn get_cframe(props: &std::collections::HashMap<String, Variant>, key: &str) -> Option<rbx_dom_weak::types::CFrame> {
    match props.get(key)? {
        Variant::CFrame(cf) => Some(*cf),
        _ => None,
    }
}

fn get_brick_color(props: &std::collections::HashMap<String, Variant>, key: &str) -> Option<Color> {
    match props.get(key)? {
        Variant::BrickColor(bc) => {
            let color3 = bc.to_color3uint8();
            Some(Color::srgb(
                color3.r as f32 / 255.0,
                color3.g as f32 / 255.0,
                color3.b as f32 / 255.0,
            ))
        }
        _ => None,
    }
}

fn get_f32(props: &std::collections::HashMap<String, Variant>, key: &str) -> Option<f32> {
    match props.get(key)? {
        Variant::Float32(f) => Some(*f),
        Variant::Float64(f) => Some(*f as f32),
        _ => None,
    }
}

fn get_bool(props: &std::collections::HashMap<String, Variant>, key: &str) -> Option<bool> {
    match props.get(key)? {
        Variant::Bool(b) => Some(*b),
        _ => None,
    }
}

fn get_material(props: &std::collections::HashMap<String, Variant>, key: &str) -> RobloxMaterial {
    match props.get(key) {
        Some(Variant::Enum(e)) => RobloxMaterial::from_enum_value(e.to_u32()),
        _ => RobloxMaterial::default(),
    }
}

fn cframe_to_transform(cframe: rbx_dom_weak::types::CFrame, _size: Vec3) -> Transform {
    let position = Vec3::new(
        cframe.position.x,
        cframe.position.y,
        cframe.position.z,
    );
    
    let rotation = Quat::from_mat3(&Mat3::from_cols(
        Vec3::new(cframe.orientation.x.x, cframe.orientation.x.y, cframe.orientation.x.z),
        Vec3::new(cframe.orientation.y.x, cframe.orientation.y.y, cframe.orientation.y.z),
        Vec3::new(cframe.orientation.z.x, cframe.orientation.z.y, cframe.orientation.z.z),
    ));
    
    Transform {
        translation: position,
        rotation,
        scale: Vec3::ONE,
    }
}