//! The skinned games share one connected-disc reader. Read each library
//! on demand and keep failures isolated to the missing source.
use crate::visuals::pack::{self, imports};
use crate::{
    darkness::movesets::{self, playstation, portable},
    settings::menu::Menu,
    startup::Destination,
    visuals::appearance::{library::Library, picker::Source},
};
use std::{path::Path, sync::Arc, thread::JoinHandle};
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
    pub fighters: Vec<portable::Source>,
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
        for game in [Destination::Kurenai, Destination::Taizen] {
            match portable::fighters(game) {
                Ok(fighters) => discs.fighters.extend(fighters),
                Err(e) => discs.errors.push(e),
            }
        }
        discs
    }
    pub fn artwork(&self, id: &str) -> imports::Textures {
        if let Some(model) = self.character(id) {
            return imports::connected(id, model.textures.iter());
        }
        let Some(body) = self.library.get(id) else {
            return Default::default();
        };
        let load = || -> Result<imports::Textures> {
            let sources = body.sources();
            let pack = pack::Pack::for_models(&body.vram, &sources)?;
            if pack.textures.is_empty() {
                return Ok(Default::default());
            }
            let regions = crate::visuals::catalog::model_regions(&body.vram, &sources);
            let pages = regions
                .into_iter()
                .filter_map(|(region, key)| Some((region, pack.textures.get(&key)?.clone())))
                .collect();
            Ok(
                tenchu_rfd::playstation_artwork(&body.parts, &body.vram, &pages)?
                    .map(|(key, image)| (key, Arc::new(image)))
                    .into_iter()
                    .collect(),
            )
        };
        load().unwrap_or_else(|e| {
            eprintln!("Artwork for {id} unavailable. Using the disc. {e}");
            Default::default()
        })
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
        let disc = crate::source::open_disc(path)?;
        for mut character in characters::load(&disc)? {
            let (name, human) = crate::darkness::models::label(&character.id, edition)?;
            if human {
                character.id = format!("pack:{}/{}", edition.prefix(), character.id);
                self.external.push((name, character));
            }
        }
        for hero in tenchu_assets::darkness::motions::combat_styles(&disc)? {
            let (id, name) = movesets::identity(edition, hero.index);
            self.fighters.push(portable::Source {
                id: id.into(),
                name,
                hero,
            });
        }
        for (fighter, hero) in tenchu_assets::darkness::motions::arena_styles(&disc)? {
            self.fighters.push(portable::Source {
                id: fighter.name.into(),
                name: format!("{} · RFD", fighter.name),
                hero,
            });
        }
        Ok(())
    }

    pub fn character(&self, id: &str) -> Option<&Character> {
        self.external
            .iter()
            .find_map(|(_, model)| (model.id == id).then_some(model))
    }

    pub fn fighter(&self, id: &str) -> Option<&tenchu_assets::darkness::motions::Hero> {
        let id = movesets::for_body(id).unwrap_or(id);
        self.fighters.iter().find(|s| s.id == id).map(|s| &s.hero)
    }

    pub fn style(
        &self,
        id: &str,
        profile: tenchu_assets::kurenai::motion::style::Fighter,
    ) -> Result<std::collections::BTreeMap<u16, tenchu_assets::kurenai::motion::Clip>> {
        let target = portable::hero(&profile, "host")?;
        let motions = if let Some(source) = self.fighter(id) {
            portable::exchange(source, &target)?
        } else {
            let body = self
                .library
                .get(id)
                .ok_or_else(|| format!("Connect the source disc for moveset {id}"))?;
            let basis = self.basis(id).ok_or("Missing character motion tables")?;
            playstation::convert_motions(&self.library, body, &target, basis)?
        };
        portable::install(profile, target.index, motions)
    }

    pub fn populate(&self, menu: &mut Menu) {
        if menu.moveset_models.is_empty() {
            menu.moveset_models
                .push((String::new(), "Original moves".into()));
        }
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
            if self.basis(&body.id).is_some()
                && crate::darkness::movesets::playstation::compatible(library, body)
            {
                menu.moveset_models.push((body.id.clone(), name.clone()));
            }
            if body.has_player_texture() {
                menu.player_models.push((body.id.clone(), name));
            }
        }

        menu.moveset_models
            .extend(self.fighters.iter().map(|s| (s.id.clone(), s.name.clone())));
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
        self.library.load_ps1_cast(&disc)?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_assets::kurenai::{self, motion::style::contact, player::Hero};
    use tenchu_taizen::{Game, Input, Language, Saves};
    #[test]
    #[ignore = "requires all five Japanese or Xbox discs and their HD artwork packs"]
    fn fitted_bodies_keep_their_source_artwork() -> Result<()> {
        let discs = Discs::read(Destination::Gaisen);
        assert!(discs.errors.is_empty(), "{:?}", discs.errors);
        let rig = discs
            .character("pack:kurenai/0")
            .ok_or("Missing Rin")?
            .mesh
            .inverse_bind;
        for id in [
            "disc:0",
            "tenchu2-jp:rikimaru",
            "pack:kurenai/0",
            "pack:taizen/0",
            "pack:rfd/pl00",
        ] {
            let (_, model) = discs.fitted_model(id, rig)?;
            let pages = discs.artwork(id);
            let count = model
                .textures
                .iter()
                .filter(|source| {
                    pages.get(&imports::key(source)).is_some_and(|painted| {
                        painted.as_ref() != *source && painted.size[0] >= source.size[0]
                    })
                })
                .count();
            eprintln!("{id} · {count} of {} pages replaced", model.textures.len());
            assert_ne!(count, 0, "{id}");
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires Gaisen, T2 JP, RFD, Kurenai and Taizen"]
    fn cross_game_styles_keep_host_timing_and_replace_live_poses() -> Result<()> {
        let discs = Discs::read(Destination::Taizen);
        assert!(discs.errors.is_empty(), "{:?}", discs.errors);
        let disc =
            |game: Destination| crate::source::open_disc(&game.connected()?.ok_or("Missing disc")?);
        let ps2 = kurenai::Assets::open(disc(Destination::Kurenai)?)?;
        let mut game = Game::new(
            tenchu_taizen::Assets::open(disc(Destination::Taizen)?)?,
            Language::Japanese,
        )?;
        let mut menu = Menu::default();
        discs.populate(&mut menu);
        for key in [
            "disc:0",
            "tenchu2-jp:rikimaru",
            "rfd:ayame",
            "kurenai/0",
            "taizen/32",
        ] {
            assert!(
                menu.moveset_models.iter().any(|(id, _)| id == key),
                "missing {key}"
            );
        }
        for (id, _) in menu.moveset_models.iter().skip(1) {
            for profile in [
                ps2.fighter(Hero::Rin)?,
                ps2.fighter(Hero::Ayame)?,
                game.fighter(2)?,
            ] {
                let old = &profile.clips[&84];
                let (start, end, _, _) = contact(old).unwrap();
                let duration = old.end;
                let clips = discs.style(id, profile).map_err(|e| format!("{id}: {e}"))?;
                let attack = &clips[&84];
                let (first, last, power, _) = contact(attack).unwrap();
                assert_eq!((duration, start, end), (attack.end, first, last), "{id}");
                assert!(power > 0);
                assert!(
                    attack
                        .frames
                        .iter()
                        .all(|frame| frame[13].iter().any(|v| *v != 0))
                );
            }
        }
        game.quick_mission(16, 2)?;
        for _ in 0..600 {
            game.tick(Input {
                buttons: if game.briefing_ready()
                    || game.in_scene() && game.frame().is_multiple_of(12)
                {
                    8
                } else {
                    0
                },
                ..Default::default()
            })?;
            game.take_movie();
            if !game.menu_controls() {
                break;
            }
        }
        for _ in 0..25 {
            game.tick(Input::default())?;
        }
        let mut original =
            Game::restore(game.assets().clone(), game.checkpoint()?, Saves::default())?;
        let id = game.player_character().ok_or("Missing live hero")?;
        game.set_moveset(id, discs.style("disc:1", game.fighter(id)?)?)?;
        for _ in 0..5 {
            original.tick(Input::default())?;
            game.tick(Input::default())?;
        }
        assert!(game.render() != original.render());
        for (a, b) in game.actors().zip(original.actors()).skip(1) {
            assert_eq!(a.action, b.action);
            assert_eq!(a.position, b.position);
        }
        Ok(())
    }
}
