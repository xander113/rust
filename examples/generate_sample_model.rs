// examples/generate_sample_model.rs

use rbx_dom_weak::{types::*, InstanceBuilder, WeakDom};
use rbx_binary::to_writer;
use std::fs::File;
use std::io::BufWriter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Generating sample model...");
    
    let mut tree = WeakDom::new(InstanceBuilder::new("DataModel"));
    let root_ref = tree.root_ref();
    
    let workspace_ref = tree.insert(root_ref, InstanceBuilder::new("Workspace").with_property("Name", "Workspace"));
    
    tree.insert(workspace_ref, InstanceBuilder::new("Part")
        .with_name("Baseplate")
        .with_property("Size", Vector3::new(512.0, 4.0, 512.0))
        .with_property("CFrame", CFrame::new(Vector3::new(0.0, -2.0, 0.0), Matrix3::identity()))
        .with_property("BrickColor", BrickColor::DarkGreen)
        .with_property("Material", Enum::from_u32(1280))
        .with_property("Anchored", true)
        .with_property("Transparency", 0.0_f32)
        .with_property("Reflectance", 0.0_f32));
    
    tree.insert(workspace_ref, InstanceBuilder::new("SpawnLocation")
        .with_name("SpawnLocation")
        .with_property("Size", Vector3::new(6.0, 1.0, 6.0))
        .with_property("CFrame", CFrame::new(Vector3::new(0.0, 10.0, 0.0), Matrix3::identity()))
        .with_property("BrickColor", BrickColor::BrightRed)
        .with_property("Material", Enum::from_u32(272))
        .with_property("Anchored", true)
        .with_property("Transparency", 0.5_f32)
        .with_property("Enabled", true)
        .with_property("Duration", 5_i32));
    
    let model_ref = tree.insert(workspace_ref, InstanceBuilder::new("Model").with_name("SampleStructures"));
    
    for i in 0..5 {
        let y = 2.0 + (i as f32 * 6.0);
        let brick_color = match i {
            0 => BrickColor::BrightBlue,
            1 => BrickColor::BrightRed,
            2 => BrickColor::BrightYellow,
            3 => BrickColor::BrightGreen,
            _ => BrickColor::White,
        };
        
        tree.insert(model_ref, InstanceBuilder::new("Part")
            .with_name(format!("Block_{}", i))
            .with_property("Size", Vector3::new(5.0, 5.0, 5.0))
            .with_property("CFrame", CFrame::new(Vector3::new(15.0, y, 0.0), Matrix3::identity()))
            .with_property("BrickColor", brick_color)
            .with_property("Material", Enum::from_u32(256))
            .with_property("Anchored", true)
            .with_property("Transparency", 0.0_f32)
            .with_property("Reflectance", 0.0_f32));
    }
    
    tree.insert(model_ref, InstanceBuilder::new("WedgePart")
        .with_name("Ramp")
        .with_property("Size", Vector3::new(10.0, 5.0, 20.0))
        .with_property("CFrame", CFrame::new(Vector3::new(-15.0, 2.5, 0.0), Matrix3::identity()))
        .with_property("BrickColor", BrickColor::Grey)
        .with_property("Material", Enum::from_u32(816))
        .with_property("Anchored", true)
        .with_property("Transparency", 0.0_f32)
        .with_property("Reflectance", 0.0_f32));
    
    tree.insert(model_ref, InstanceBuilder::new("Part")
        .with_name("AirPlatform")
        .with_property("Size", Vector3::new(20.0, 2.0, 20.0))
        .with_property("CFrame", CFrame::new(Vector3::new(0.0, 30.0, 30.0), Matrix3::identity()))
        .with_property("BrickColor", BrickColor::White)
        .with_property("Material", Enum::from_u32(272))
        .with_property("Anchored", true)
        .with_property("Transparency", 0.0_f32)
        .with_property("Reflectance", 0.3_f32));
    
    for i in 0..4 {
        let angle = (i as f32) * std::f32::consts::PI / 2.0;
        let x = angle.cos() * 25.0;
        let z = angle.sin() * 25.0;
        
        let cos_a = angle.cos();
        let sin_a = angle.sin();
        let rotation_matrix = Matrix3::new(
            Vector3::new(cos_a, 0.0, sin_a),
            Vector3::new(0.0, 1.0, 0.0),
            Vector3::new(-sin_a, 0.0, cos_a),
        );
        
        tree.insert(model_ref, InstanceBuilder::new("Part")
            .with_name(format!("Wall_{}", i))
            .with_property("Size", Vector3::new(2.0, 10.0, 15.0))
            .with_property("CFrame", CFrame::new(Vector3::new(x, 5.0, z), rotation_matrix))
            .with_property("BrickColor", BrickColor::BrightYellow)
            .with_property("Material", Enum::from_u32(848))
            .with_property("Anchored", true)
            .with_property("Transparency", 0.0_f32)
            .with_property("Reflectance", 0.0_f32));
    }
    
    tree.insert(model_ref, InstanceBuilder::new("Part")
        .with_name("GlassCube")
        .with_property("Size", Vector3::new(8.0, 8.0, 8.0))
        .with_property("CFrame", CFrame::new(Vector3::new(-30.0, 4.0, -30.0), Matrix3::identity()))
        .with_property("BrickColor", BrickColor::LightBlue)
        .with_property("Material", Enum::from_u32(1568))
        .with_property("Anchored", true)
        .with_property("Transparency", 0.7_f32)
        .with_property("Reflectance", 0.5_f32));
    
    tree.insert(model_ref, InstanceBuilder::new("Part")
        .with_name("NeonPillar")
        .with_property("Size", Vector3::new(3.0, 25.0, 3.0))
        .with_property("CFrame", CFrame::new(Vector3::new(30.0, 12.5, -30.0), Matrix3::identity()))
        .with_property("BrickColor", BrickColor::BrightGreen)
        .with_property("Material", Enum::from_u32(1792))
        .with_property("Anchored", true)
        .with_property("Transparency", 0.0_f32)
        .with_property("Reflectance", 0.0_f32));
    
    tree.insert(model_ref, InstanceBuilder::new("Part")
        .with_name("Bridge")
        .with_property("Size", Vector3::new(40.0, 1.0, 8.0))
        .with_property("CFrame", CFrame::new(Vector3::new(0.0, 15.0, -50.0), Matrix3::identity()))
        .with_property("BrickColor", BrickColor::DarkGrey)
        .with_property("Material", Enum::from_u32(1088))
        .with_property("Anchored", true)
        .with_property("Transparency", 0.0_f32)
        .with_property("Reflectance", 0.8_f32));
    
    for i in 0..3 {
        tree.insert(workspace_ref, InstanceBuilder::new("Part")
            .with_name(format!("DynamicBlock_{}", i))
            .with_property("Size", Vector3::new(4.0, 4.0, 4.0))
            .with_property("CFrame", CFrame::new(Vector3::new(-10.0 + (i as f32 * 5.0), 50.0, 20.0), Matrix3::identity()))
            .with_property("BrickColor", BrickColor::BrightOrange)
            .with_property("Material", Enum::from_u32(528))
            .with_property("Anchored", false)
            .with_property("Transparency", 0.0_f32)
            .with_property("Reflectance", 0.0_f32));
    }
    
    let output_path = "assets/models/world.rbxm";
    if let Some(parent) = std::path::Path::new(output_path).parent() {
        std::fs::create_dir_all(parent)?;
    }
    
    let file = File::create(output_path)?;
    let writer = BufWriter::new(file);
    to_writer(writer, &tree, &[tree.root_ref()])?;
    
    println!("✓ Sample model generated: {}", output_path);
    Ok(())
}