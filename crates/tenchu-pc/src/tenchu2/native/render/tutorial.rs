use crate::{render_effects, render_mesh, renderer::Renderer, visuals::models::Material};
use std::sync::Arc;
use tenchu_assets::{script::Language, tenchu2::tutorial::captions::Captions};

#[derive(Default)]
pub(super) struct Drawing {
    original: Option<Sheets>,
    english: Option<Sheets>,
    requested_english: bool,
}

struct Sheets {
    source: Arc<Captions>,
    materials: [u32; 3],
}

impl Sheets {
    fn new(source: Arc<Captions>, renderer: &mut Renderer) -> Self {
        let materials = std::array::from_fn(|i| {
            let image = crate::frontend::draw::pixels(&source.images[i]);
            renderer.bind_material(&Material {
                id: crate::frontend::draw::identity(&image),
                image: Arc::new(image),
                region: None,
                animation: None,
            })
        });
        Self { source, materials }
    }
}

impl Drawing {
    pub fn new(source: Option<&Arc<Captions>>, renderer: &mut Renderer) -> Self {
        Self {
            original: source.map(|source| Sheets::new(source.clone(), renderer)),
            ..Default::default()
        }
    }

    pub fn append(
        &mut self,
        surfaces: &mut Vec<render_effects::Surface>,
        session: &super::super::Session,
        language: Option<Language>,
        renderer: &mut Renderer,
    ) {
        let english = language == Some(Language::English);
        if english && !self.requested_english && self.english.is_none() && self.original.is_some() {
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(disc) = crate::tenchu2::discs::open(tenchu_assets::tenchu2::Edition::Europe)
            {
                match Captions::load(&disc) {
                    Ok(source) => self.english = Some(Sheets::new(Arc::new(source), renderer)),
                    Err(error) => eprintln!("English training captions unavailable: {error}"),
                }
            }
            #[cfg(target_arch = "wasm32")]
            let _ = renderer;
        }
        self.requested_english = english;
        let sheets = if english { self.english.as_ref() } else { None }.or(self.original.as_ref());
        let Some(sheets) = sheets else { return };
        let Some(training) = &session.world.tutorial else {
            return;
        };
        if training.state.lesson.is_none() {
            return;
        }
        let Some(caption) = training
            .state
            .spoken
            .and_then(|cue| sheets.source.caption(cue, session.assets.hero))
        else {
            return;
        };
        let image = &sheets.source.images[caption.sheet];
        let top = -80.0 - caption.pivot as f32;
        let bottom = top + caption.height as f32;
        let mut vertices = render_effects::quad(
            [
                [-128.0, top, render_effects::depth(16.0)],
                [128.0, top, render_effects::depth(16.0)],
                [-128.0, bottom, render_effects::depth(16.0)],
                [128.0, bottom, render_effects::depth(16.0)],
            ],
            [[1.0; 3]; 4],
            None,
            0,
        );
        for vertex in &mut vertices {
            vertex.flags |= render_mesh::UI | render_mesh::TEXTURED;
            vertex.material = sheets.materials[caption.sheet];
            vertex.uv = [
                vertex.position[0] / 256.0,
                (caption.top as f32 + vertex.position[1] - top) / image.size[1] as f32 - 0.5,
            ];
        }
        surfaces.push(render_effects::Surface {
            depth: 16.0,
            blend: 0,
            vertices,
        });
    }
}

#[cfg(test)]
mod tests;
