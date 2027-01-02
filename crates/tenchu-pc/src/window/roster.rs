//! The skinned games share one connected-disc reader. Read each library
//! on demand and keep failures isolated to the missing source.
use crate::{
    settings::menu::Menu,
    startup::Destination,
    visuals::appearance::{library::Library, picker::Source},
};
use std::{path::Path, thread::JoinHandle};
use tenchu_assets::{
    Result,
    darkness::characters::{self, Character},
    executable::Executable,
};

#[derive(Default)]
pub(super) struct Roster {
    pub discs: Option<Discs>,
    loading: Option<JoinHandle<Discs>>,
}

#[derive(Default)]
pub(super) struct Discs {
    pub library: Library,
    splines: Vec<(Source, [[i16; 4]; 33])>,
    pub external: Vec<(String, Character)>,
    pub errors: Vec<String>,
}

impl Discs {
    fn read(target: Destination) -> Self {
        let mut discs = Self::default();
        if let Err(error) = discs.gaisen() {
            discs.errors.push(format!("Shinobi Gaisen · {error}"));
        }
        if let Some(path) = crate::tenchu1::discs::path(tenchu_assets::tenchu1::Edition::Demo)
            && let Err(error) =
                crate::source::open_disc(&path).and_then(|disc| discs.library.load_demo(&disc))
        {
            discs.errors.push(format!("T1 demo · {error}"));
        }
        for (edition, path) in crate::tenchu2::menu::known_discs() {
            if let Err(error) = discs.tenchu2(&path, Source::of(edition.model_prefix())) {
                discs.errors.push(format!("{} · {error}", edition.name()));
            }
        }
        for (edition, path) in crate::darkness::known_discs() {
            if target == Destination::Darkness && edition == crate::darkness::Edition::Xbox {
                continue;
            }
            if let Err(error) = discs.darkness(&path, edition) {
                discs.errors.push(format!("{} · {error}", edition.name()));
            }
        }
        if target != Destination::Kurenai
            && let Err(error) = crate::kurenai::models::connected(|name, mut character| {
                character.id.insert_str(0, "pack:");
                discs.external.push((name, character));
                Ok(())
            })
        {
            discs.errors.push(format!("Kurenai · {error}"));
        }
        if target != Destination::Taizen
            && let Err(error) = super::taizen::connected_models(|name, mut character| {
                character.id.insert_str(0, "pack:");
                discs.external.push((name, character));
                Ok(())
            })
        {
            discs.errors.push(format!("Shinobi Taizen · {error}"));
        }
        discs
    }
    pub fn fitted_model(&self, id: &str, target: [[f32; 16]; 31]) -> Result<(usize, Character)> {
        let (index, character) = if let Some((i, (_, model))) = self
            .external
            .iter()
            .enumerate()
            .find(|(_, (_, m))| m.id == id)
        {
            let mut mesh = model.mesh.clone();
            tenchu_rfd::fit_body(&mut mesh, target);
            (
                self.library.bodies.len() + i,
                Character {
                    id: model.id.clone(),
                    mesh,
                    textures: model.textures.clone(),
                },
            )
        } else {
            let i = self
                .library
                .bodies
                .iter()
                .position(|b| b.id == id)
                .ok_or_else(|| format!("Connect the source disc for {id}"))?;
            let body = &self.library.bodies[i];
            (
                i,
                tenchu_rfd::playstation_character(id, &body.parts, &body.vram, target)?,
            )
        };
        Ok((index, character))
    }

    fn darkness(&mut self, path: &Path, edition: crate::darkness::Edition) -> Result<()> {
        for mut character in characters::load(&crate::source::open_disc(path)?)? {
            let (name, human) = crate::darkness::models::label(&character.id, edition)?;
            if human {
                character.id = format!("pack:{}/{}", edition.prefix(), character.id);
                self.external.push((name, character));
            }
        }
        Ok(())
    }

    pub fn character(&self, id: &str) -> Option<&Character> {
        self.external
            .iter()
            .find_map(|(_, model)| (model.id == id).then_some(model))
    }

    pub fn populate(&self, menu: &mut Menu, styles: bool) {
        menu.cast.status = self.errors.join("\n");
        let library = &self.library;
        let mut bodies: Vec<_> = library.bodies.iter().collect();
        bodies.sort_by_key(|body| match body.id.split_once(':').map(|(_, name)| name) {
            Some("0" | "rikimaru") => 0,
            Some("1" | "ayame") => 1,
            Some("tatumaru") => 2,
            _ => 3,
        });
        for body in bodies {
            if body.parts.len() != 15
                || !body
                    .parts
                    .iter()
                    .flat_map(|p| &p.geometry)
                    .any(|g| !g.faces.is_empty())
            {
                continue;
            }
            let source = Source::of(&body.id).name();
            let name = if body.is_tenchu2() {
                body.name.clone()
            } else {
                format!("{} · {source}", body.name)
            };
            if styles
                && self.basis(&body.id).is_some()
                && crate::darkness::movesets::playstation::compatible(library, body)
            {
                menu.moveset_models.push((body.id.clone(), name.clone()));
            }
            if body.has_player_texture() {
                menu.player_models.push((body.id.clone(), name));
            }
        }

        menu.player_models.extend(
            self.external
                .iter()
                .map(|(name, model)| (model.id.clone(), name.clone())),
        );
    }

    pub fn gaisen(&mut self) -> Result<()> {
        if let Some(path) = Destination::Gaisen.connected()? {
            let assets = crate::startup::open(&path)?;
            self.library = Library::load_gaisen(&assets)?;
            let basis = Executable::new(&assets.executable)?.math_tables()?.hermite;
            self.splines.push((Source::Gaisen, basis));
        }
        Ok(())
    }

    fn tenchu2(&mut self, path: &Path, source: Source) -> Result<()> {
        let disc = crate::source::open_disc(path)?;
        self.library.load_tenchu2(&disc)?;
        self.splines.push((
            source,
            tenchu_assets::tenchu2::motions::spline_basis(&disc)?,
        ));
        Ok(())
    }

    pub fn basis(&self, id: &str) -> Option<&[[i16; 4]; 33]> {
        let source = Source::of(id);
        self.splines
            .iter()
            .find(|(s, _)| *s == source)
            .map(|(_, basis)| basis)
    }
}

impl Roster {
    pub fn load(&mut self, target: Destination, wait: bool) -> Option<&Discs> {
        if self.discs.is_none() {
            if self.loading.is_none() {
                match std::thread::Builder::new()
                    .name("Player models".into())
                    .stack_size(8 << 20)
                    .spawn(move || Discs::read(target))
                {
                    Ok(job) => self.loading = Some(job),
                    Err(error) => {
                        return Some(self.discs.insert(Discs {
                            errors: vec![error.to_string()],
                            ..Default::default()
                        }));
                    }
                }
            }
            if !wait && self.loading.as_ref().is_some_and(|job| !job.is_finished()) {
                return None;
            }
            self.discs = Some(
                self.loading
                    .take()
                    .unwrap()
                    .join()
                    .unwrap_or_else(|_| Discs {
                        errors: vec!["Could not read the connected character library.".into()],
                        ..Default::default()
                    }),
            );
        }
        self.discs.as_ref()
    }
}
