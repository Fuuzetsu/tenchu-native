use super::*;
use crate::visuals::death::Source as DeathSource;

#[derive(Default)]
pub(super) struct Viewer {
    source: DeathSource,
    index: usize,
    key: Option<(String, DeathSource, i16)>,
    preview: Option<Result<Preview>>,
    frame: f64,
    previous_time: Option<f64>,
    paused: bool,
}

impl State<'_> {
    pub fn show_deaths(&mut self, ui: &mut egui::Ui, settings: &Settings, edits: &mut Vec<Edit>) {
        self.picker.costume(settings);
        ui.collapsing("Choose and preview death animations", |ui| {
            let Some(library) = self.library else {
                ui.weak("Load the character library to preview death animations.");
                return;
            };
            let mut viewer = std::mem::take(&mut self.picker.deaths);
            viewer.show(ui, settings, self, library, edits);
            self.picker.deaths = viewer;
        });
    }
}

impl Viewer {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        settings: &Settings,
        state: &State<'_>,
        library: &Library,
        edits: &mut Vec<Edit>,
    ) {
        ui.weak("Check the clips to include in ordinary combat deaths. The source and chance above still apply. With no eligible clips the original animation plays.");
        ui.horizontal_wrapped(|ui| {
            for source in DeathSource::ALL {
                if ui
                    .selectable_value(&mut self.source, source, source.name())
                    .changed()
                {
                    self.index = 0;
                }
            }
        });
        let choices: Vec<_> = library
            .death_clips
            .iter()
            .filter(|(source, _)| self.source.accepts(*source == DeathSource::Tenchu1))
            .collect();
        if choices.is_empty() {
            ui.weak("Connect this game's disc in F6 to preview its animations.");
            self.previous_time = None;
            return;
        }
        self.index = self.index.min(choices.len() - 1);
        let mut excluded = settings.death_excluded.clone();
        let checked = choices
            .iter()
            .filter(|(source, clip)| !excluded.contains(&(*source, clip.id)))
            .count();
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{checked} of {} checked", choices.len()));
            if ui.button("Select all shown").clicked() {
                for (source, clip) in &choices {
                    excluded.remove(&(*source, clip.id));
                }
            }
            if ui.button("Clear shown").clicked() {
                excluded.extend(choices.iter().map(|(source, clip)| (*source, clip.id)));
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (i, (source, clip)) in choices.iter().enumerate() {
                let key = (*source, clip.id);
                let mut selected = !excluded.contains(&key);
                let title = format!(
                    "T{} · {}",
                    if *source == DeathSource::Tenchu1 {
                        1
                    } else {
                        2
                    },
                    clip.id
                );
                if ui.checkbox(&mut selected, title).changed() {
                    self.index = i;
                    if selected {
                        excluded.remove(&key);
                    } else {
                        excluded.insert(key);
                    }
                }
            }
        });
        if excluded != settings.death_excluded {
            edits.push(Edit::Preference(Preference::DeathClips(excluded)));
        }
        let label = |i: usize| {
            format!(
                "{} · clip {} ({}/{})",
                choices[i].0.name(),
                choices[i].1.id,
                i + 1,
                choices.len()
            )
        };
        ui.horizontal_wrapped(|ui| {
            if ui.button("Previous").clicked() {
                self.index = (self.index + choices.len() - 1) % choices.len();
            }
            egui::ComboBox::from_id_salt("death-preview-clip")
                .selected_text(label(self.index))
                .show_ui(ui, |ui| {
                    for i in 0..choices.len() {
                        ui.selectable_value(&mut self.index, i, label(i));
                    }
                });
            if ui.button("Next").clicked() {
                self.index = (self.index + 1) % choices.len();
            }
            if ui.button("Copy clip ID").clicked() {
                ui.ctx().copy_text(label(self.index));
            }
        });
        let (source, clip) = choices[self.index];
        let model = if settings.player_model.is_empty() {
            state
                .original_model
                .clone()
                .unwrap_or_else(|| format!("disc:{}", state.game.player().rendered_mesh_kind))
        } else {
            settings.player_model.clone()
        };
        let key = (model, *source, clip.id);
        if self.key.as_ref() != Some(&key) {
            self.preview = Some(Preview::death(&key.0, clip, state));
            self.key = Some(key);
            self.frame = 0.0;
            self.previous_time = None;
        }
        let now = ui.input(|i| i.time);
        if !self.paused
            && let Some(previous) = self.previous_time
        {
            self.frame = (self.frame + (now - previous).clamp(0.0, 0.1) * 30.0)
                .min(f64::from(clip.duration));
        }
        self.previous_time = Some(now);
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if self.paused { "Play" } else { "Pause" })
                .clicked()
            {
                self.paused = !self.paused;
                if !self.paused && self.frame >= f64::from(clip.duration) {
                    self.frame = 0.0;
                }
            }
            if ui.button("Replay").clicked() {
                self.frame = 0.0;
                self.paused = false;
            }
            if ui
                .add(
                    egui::Slider::new(&mut self.frame, 0.0..=f64::from(clip.duration))
                        .integer()
                        .text("Frame"),
                )
                .changed()
            {
                self.paused = true;
            }
        });
        let width = ui.available_width().min(480.0);
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(width, width * 0.7), egui::Sense::hover());
        if !rect.is_positive() || !ui.is_rect_visible(rect) {
            return;
        }
        ui.painter()
            .rect_filled(rect, 6.0, egui::Color32::from_rgb(16, 24, 30));
        match self.preview.as_mut().unwrap() {
            Ok(preview) => {
                let mut frame = Frame::new(
                    [rect.width().ceil() as usize, rect.height().ceil() as usize],
                    Arc::default(),
                );
                preview.paint(&mut frame, rect, rect.min, self.frame / 30.0, state.game);
                ui.painter().add(egui_wgpu::Callback::new_paint_callback(
                    rect,
                    gpu::Paint::DeathPreview(Arc::new(frame)),
                ));
            }
            Err(error) => {
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    error,
                    egui::FontId::proportional(12.0),
                    egui::Color32::LIGHT_RED,
                );
            }
        }
        if !self.paused && self.frame < f64::from(clip.duration) {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(33));
        }
    }
}

impl Preview {
    pub(super) fn death(id: &str, clip: &Clip, state: &State<'_>) -> Result<Self> {
        let mut preview = Self::new(id, state)?;
        if preview.appearance.parts.len() != 15 {
            return Err("Choose a humanoid player model to preview these deaths".into());
        }
        preview.motion = Motion::new(&preview.appearance.parts)?;
        preview.motion.clip = Some(0);
        preview.clips = vec![clip.clone()];
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for tick in (0..=clip.duration).step_by(10).chain([clip.duration]) {
            preview.motion.count = tick;
            preview.motion.loops = 0;
            preview
                .motion
                .step(&preview.clips, &state.game.math.tables.hermite)?;
            let matrices = preview
                .motion
                .pose
                .matrices(&state.game.math, Matrix::default());
            preview.appearance.meshes.pose_skin(&matrices, None);
            for (part, matrix) in preview.appearance.parts.iter().zip(matrices) {
                preview.appearance.meshes.visit(
                    &part.geometry,
                    matrix,
                    false,
                    0,
                    None,
                    |triangle| {
                        for vertex in triangle {
                            let p = Vec3::from(vertex.position);
                            min = min.min(p);
                            max = max.max(p);
                        }
                    },
                );
            }
        }
        preview.center = (min + max) * 0.5;
        preview.extent = (max - min).length().max(1.0) * 0.62;
        Ok(preview)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires both discs; preview every ordinary death, scrub in either direction and hold the last pose without touching the game"]
    fn death_previews_scrub_and_frame_every_clip() {
        let assets =
            crate::startup::open(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap();
        let disc =
            crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
        let mut clips = crate::visuals::death::catalog::tenchu1(&assets)
            .unwrap()
            .into_iter()
            .map(|clip| ("t1", clip))
            .collect::<Vec<_>>();
        clips.extend(
            crate::visuals::death::catalog::tenchu2(&disc)
                .unwrap()
                .into_iter()
                .map(|clip| ("t2", clip)),
        );
        let output = std::env::var_os("TENCHU_DEATH_VIEWER_REVIEW").map(std::path::PathBuf::from);
        if let Some(path) = &output {
            std::fs::create_dir_all(path).unwrap();
        }
        for character in 0..2 {
            let game = crate::session::Options {
                character,
                ..Default::default()
            }
            .load(&assets)
            .unwrap();
            let before = postcard::to_allocvec(&game).unwrap();
            let mut picker = Picker::default();
            let bodies = Pack::default();
            let state = State {
                picker: &mut picker,
                library: None,
                bodies: &bodies,
                game: &game,
                original_model: None,
            };
            for (source, clip) in &clips {
                let mut preview = Preview::death("", clip, &state).unwrap();
                let mut final_pose = None;
                for tick in [clip.duration, 0, clip.duration / 2, clip.duration] {
                    let mut canvas = crate::frontend::raster::Canvas::with_size([384, 384]);
                    canvas.clear();
                    let mut count = 0;
                    preview.visit(
                        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(384.0, 384.0)),
                        egui::Pos2::ZERO,
                        f64::from(tick) / 30.0,
                        &game,
                        |_, image, vertices| {
                            count += 1;
                            assert!(
                                vertices
                                    .iter()
                                    .all(|v| v.position.is_finite() && v.uv.is_finite())
                            );
                            if output.is_some() && character == 0 && tick == clip.duration / 2 {
                                canvas.triangle(vertices, Blend::Opaque, |uv| {
                                    let [w, h] = image.size;
                                    let x = (uv.x * w as f32).floor() as i32;
                                    let y = (uv.y * h as f32).floor() as i32;
                                    let at = (y.rem_euclid(h as i32) as usize * w as usize
                                        + x.rem_euclid(w as i32) as usize)
                                        * 4;
                                    let pixel = &image.rgba[at..at + 4];
                                    if pixel[3] < 128 {
                                        0
                                    } else {
                                        u16::from(pixel[0] >> 3)
                                            | u16::from(pixel[1] >> 3) << 5
                                            | u16::from(pixel[2] >> 3) << 10
                                            | 0x8000
                                    }
                                });
                            }
                        },
                    );
                    assert!(count > 0);
                    if tick == clip.duration {
                        let pose = postcard::to_allocvec(&preview.motion.pose).unwrap();
                        if let Some(previous) = &final_pose {
                            assert_eq!(previous, &pose);
                        }
                        final_pose = Some(pose);
                    }
                    if character == 0
                        && tick == clip.duration / 2
                        && let Some(path) = &output
                    {
                        let file = std::fs::File::create(
                            path.join(format!("{source}-clip-{}.png", clip.id)),
                        )
                        .unwrap();
                        let mut encoder = png::Encoder::new(file, 384, 384);
                        encoder.set_color(png::ColorType::Rgba);
                        encoder.set_depth(png::BitDepth::Eight);
                        encoder
                            .write_header()
                            .unwrap()
                            .write_image_data(&canvas.pixels)
                            .unwrap();
                    }
                }
            }
            assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
        }
    }
}
