use super::*;
use crate::settings::{Graphics, WeatherMode, presets};
use std::{fs, path::PathBuf, process::Command};
use wgpu::naga::{
    back::spv,
    proc::{BoundsCheckPolicies, BoundsCheckPolicy},
    valid::{Capabilities, ValidationFlags, Validator},
};

#[test]
#[ignore = "requires Vulkan, TENCHU_MALIOC and TENCHU_MALI_REVIEW; exercises the Mali compiler that crashes on the former alpha shader"]
fn scene_shaders_compile() {
    let compiler = std::env::var_os("TENCHU_MALIOC").expect("Set TENCHU_MALIOC to Arm's malioc");
    let output = PathBuf::from(
        std::env::var_os("TENCHU_MALI_REVIEW").expect("Set TENCHU_MALI_REVIEW outside Git"),
    );
    let core = std::env::var("TENCHU_MALI_CORE").unwrap_or_else(|_| "Mali-G76".into());
    fs::create_dir_all(&output).unwrap();
    let (renderer, _) = fixture(&Vram::default());
    assert!(!renderer.gl, "Use WGPU_BACKEND=vulkan");
    let mut count = 0;
    for (name, preset, weather) in [
        ("original", 0, WeatherMode::Original),
        ("modern-low", presets::MODERN_LOW, WeatherMode::Original),
        ("modern-high", presets::MODERN_HIGH, WeatherMode::Original),
        ("modern-ultra", presets::MODERN_ULTRA, WeatherMode::Original),
        ("rainstorm", presets::MODERN_ULTRA, WeatherMode::Rainstorm),
        ("blizzard", presets::MODERN_ULTRA, WeatherMode::Blizzard),
    ] {
        let mut graphics = Graphics::default();
        graphics.set_preset(preset);
        graphics.weather.mode = weather;
        let source = pipelines::Options::new(&graphics, graphics.samples).source(
            &renderer.device,
            false,
            include_str!("../blood_composite.wgsl"),
        );
        fs::write(output.join(format!("{name}.wgsl")), &source).unwrap();
        let module = wgpu::naga::front::wgsl::parse_str(&source).unwrap();
        let info = Validator::new(ValidationFlags::all(), Capabilities::all())
            .validate(&module)
            .unwrap();
        for entry in &module.entry_points {
            for checked_images in [true, false] {
                let options = spv::Options {
                    flags: spv::WriterFlags::LABEL_VARYINGS | spv::WriterFlags::FORCE_POINT_SIZE,
                    bounds_check_policies: BoundsCheckPolicies {
                        index: BoundsCheckPolicy::Restrict,
                        buffer: BoundsCheckPolicy::Restrict,
                        image_load: if checked_images {
                            BoundsCheckPolicy::Restrict
                        } else {
                            BoundsCheckPolicy::Unchecked
                        },
                        binding_array: BoundsCheckPolicy::Unchecked,
                    },
                    ..Default::default()
                };
                let pipeline = spv::PipelineOptions {
                    shader_stage: entry.stage,
                    entry_point: entry.name.clone(),
                };
                let words = spv::write_vec(&module, &info, &options, Some(&pipeline)).unwrap();
                let path = output.join(format!("{name}-{}-{checked_images}.spv", entry.name));
                fs::write(
                    &path,
                    words
                        .iter()
                        .flat_map(|word| word.to_le_bytes())
                        .collect::<Vec<_>>(),
                )
                .unwrap();
                let result = Command::new(&compiler)
                    .args([
                        "--vulkan",
                        if entry.stage == wgpu::naga::ShaderStage::Vertex {
                            "--vertex"
                        } else {
                            "--fragment"
                        },
                        "--spirv",
                        "--core",
                        &core,
                        "--name",
                        &entry.name,
                    ])
                    .arg(&path)
                    .output()
                    .expect("Run Arm's Mali Offline Compiler");
                let log = format!(
                    "{}{}",
                    String::from_utf8_lossy(&result.stdout),
                    String::from_utf8_lossy(&result.stderr)
                );
                fs::write(path.with_extension("log"), &log).unwrap();
                assert!(
                    result.status.success(),
                    "{}: {}\n{log}",
                    path.display(),
                    result.status
                );
                count += 1;
            }
        }
        eprintln!("{name}: all scene entry points compiled for {core}");
    }
    eprintln!("{count} Mali shader variants compiled");
}
