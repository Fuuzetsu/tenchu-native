use super::*;

#[test]
#[ignore = "requires Gaisen, connected demo and TENCHU_MODEL_REVIEW; captures demo models using the actual picker renderer"]
fn demo_characters_gallery_review() {
    let assets = crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
    let library = Library::load(&assets).unwrap();
    let game = crate::session::Options::default().load(&assets).unwrap();
    let before = postcard::to_allocvec(&game).unwrap();
    let output = std::path::PathBuf::from(std::env::var_os("TENCHU_MODEL_REVIEW").unwrap());
    std::fs::create_dir_all(&output).unwrap();
    let mut picker = Picker::default();
    let bodies = Pack::default();
    let models = library
        .bodies
        .iter()
        .filter(|b| b.id.starts_with("demo:"))
        .map(|b| b.id.as_str())
        .collect::<Vec<_>>();
    assert!(
        models.contains(&"demo:ONIKAGE")
            && models.contains(&"demo:0")
            && models.contains(&"demo:1")
    );
    for id in models.into_iter().chain(["disc:96", "disc:97", "disc:98"]) {
        let state = State {
            picker: &mut picker,
            library: Some(&library),
            bodies: &bodies,
            game: &game,
            original_model: None,
        };
        let mut preview = Preview::new(id, &state).unwrap();
        let mut canvas = crate::frontend::raster::Canvas::with_size([512, 512]);
        canvas.clear();
        preview.visit(
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(512., 512.)),
            egui::Pos2::ZERO,
            0.0,
            &game,
            |_, image, vertices| {
                canvas.triangle(vertices, Blend::Opaque, |uv| {
                    let [w, h] = image.size;
                    let x = (uv.x * w as f32).floor() as i32;
                    let y = (uv.y * h as f32).floor() as i32;
                    let at = (y.rem_euclid(h as i32) as usize * w as usize
                        + x.rem_euclid(w as i32) as usize)
                        * 4;
                    let p = &image.rgba[at..at + 4];
                    if p[3] < 128 {
                        0
                    } else {
                        u16::from(p[0] >> 3)
                            | u16::from(p[1] >> 3) << 5
                            | u16::from(p[2] >> 3) << 10
                            | 0x8000
                    }
                });
            },
        );
        assert!(
            canvas
                .pixels
                .chunks_exact(4)
                .any(|p| p[0] > 8 || p[1] > 8 || p[2] > 8),
            "invisible {id}"
        );
        let file =
            std::fs::File::create(output.join(format!("{}.png", id.replace(':', "-")))).unwrap();
        let mut encoder = png::Encoder::new(file, 512, 512);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .unwrap()
            .write_image_data(&canvas.pixels)
            .unwrap();
    }
    assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
}
