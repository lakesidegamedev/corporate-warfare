//! Visual regression capture for the four scenarios: day and night views rendered offscreen.
//! Nothing is written unless CW_RENDER_DIR is set, where PNGs are saved as CI artifacts; the
//! test still checks every frame is drawn and non-blank. Skips cleanly with no GPU adapter.

use std::path::{Path, PathBuf};

use cw_render::{AssetDirs, Camera, Renderer, SCENARIOS, Scene, SceneOptions, Style};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn save_png(path: &Path, w: u32, h: u32, rgba: &[u8]) {
    let rgb: Vec<u8> = rgba
        .chunks_exact(4)
        .flat_map(|p| [p[0], p[1], p[2]])
        .collect();
    image::save_buffer(path, &rgb, w, h, image::ExtendedColorType::Rgb8).expect("write png");
}

#[test]
fn all_four_scenarios_render_day_and_night() {
    let Ok(mut renderer) = Renderer::new() else {
        eprintln!("skipping: no GPU adapter");
        return;
    };
    let out = std::env::var("CW_RENDER_DIR").ok().map(PathBuf::from);
    if let Some(dir) = &out {
        std::fs::create_dir_all(dir).expect("render directory");
    }
    let repo = repo();
    let assets = AssetDirs {
        resources: &repo.join("apple/Resources"),
        baked: &repo.join("crates/cw-render/assets"),
    };
    let day = Style {
        pixel_scale: 1,
        ..Style::default()
    };
    let night = Style {
        pixel_scale: 1,
        ..Style::night()
    };
    let camera = Camera::scenario();
    for spec in &SCENARIOS {
        let mut scene =
            Scene::for_scenario(&assets, spec, &SceneOptions::default()).expect("scene");
        scene.set_week(28);
        for (label, style) in [("day", &day), ("night", &night)] {
            let frame = renderer.render_to_rgba(&scene, &camera, style, 640, 400);
            assert_eq!(
                (frame.width, frame.height),
                (640, 400),
                "{} {label}",
                spec.id
            );
            let lit = frame
                .rgba
                .chunks_exact(4)
                .filter(|p| p[0] > 16 || p[1] > 16 || p[2] > 16)
                .count();
            assert!(lit > 640 * 400 / 4, "{} {label} drew mostly dark", spec.id);
            if let Some(dir) = &out {
                save_png(
                    &dir.join(format!("{}-{label}.png", spec.id)),
                    frame.width,
                    frame.height,
                    &frame.rgba,
                );
            }
        }
    }
}
