mod preview;
use super::{Destination, Game, Menu, Result};
use crate::darkness::movesets::playstation;
use crate::visuals::appearance::{library::Library, picker::Source};
use std::{path::Path, sync::Arc, thread::JoinHandle};
use tenchu_assets::{darkness::motions, executable::Executable};

#[derive(Default)]
pub(super) struct Cast {
    discs: Option<Discs>,
    heroes: Vec<motions::Hero>,
    loading: Option<JoinHandle<Discs>>,
}

#[derive(Default)]
struct Discs {
    library: Library,
    splines: Vec<(Source, [[i16; 4]; 33])>,
    errors: Vec<String>,
}

impl Discs {
    fn read() -> Self {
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
        discs
    }

    fn gaisen(&mut self) -> Result<()> {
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

    fn basis(&self, id: &str) -> Option<&[[i16; 4]; 33]> {
        let source = Source::of(id);
        self.splines
            .iter()
            .find(|(s, _)| *s == source)
            .map(|(_, basis)| basis)
    }
}

impl Cast {
    pub(super) fn randomizer_catalog(&self) -> crate::randomizer::Catalog {
        let mut catalog = crate::randomizer::Catalog::darkness();
        if let Some(discs) = &self.discs {
            catalog.darkness_bodies(&discs.library);
        }
        catalog
    }

    pub(super) fn dress_patrols(&self, game: &mut Game, bodies: &[Option<String>]) -> Result<()> {
        for (slot, id) in bodies.iter().enumerate() {
            let Some(id) = id else { continue };
            let body = self
                .discs
                .as_ref()
                .and_then(|discs| discs.library.get(id))
                .ok_or_else(|| {
                    format!(
                        "Connect the {} disc for enemy model {id}.",
                        Source::of(id).name()
                    )
                })?;
            game.set_playstation_patrol_body(slot, id, &body.parts, &body.vram)?;
        }
        Ok(())
    }

    pub(super) fn load(&mut self, menu: &mut Menu, wait: bool) {
        if self.discs.is_some() {
            return;
        }
        if self.loading.is_none() {
            match std::thread::Builder::new()
                .name("Player models".into())
                .stack_size(8 << 20)
                .spawn(Discs::read)
            {
                Ok(job) => self.loading = Some(job),
                Err(error) => {
                    menu.cast.status = error.to_string();
                    self.discs = Some(Discs::default());
                    return;
                }
            }
        }
        if !wait && self.loading.as_ref().is_some_and(|job| !job.is_finished()) {
            menu.cast.loading = true;
            return;
        }
        menu.cast.loading = false;
        let discs = self
            .loading
            .take()
            .unwrap()
            .join()
            .unwrap_or_else(|_| Discs {
                errors: vec!["Could not read the PlayStation character library.".into()],
                ..Default::default()
            });
        menu.cast.status = discs.errors.join("\n");
        let library = &discs.library;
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
            if discs.basis(&body.id).is_some() && playstation::compatible(library, body) {
                menu.moveset_models.push((body.id.clone(), name.clone()));
            }
            menu.player_models.push((body.id.clone(), name));
        }
        self.discs = Some(discs);
    }

    fn load_heroes(&mut self, xbox: &Path) -> Result<()> {
        if self.heroes.is_empty() {
            self.heroes = motions::load(&crate::source::open_disc(xbox)?)?;
        }
        Ok(())
    }

    pub(super) fn select_style(
        &mut self,
        game: &mut Game,
        xbox: &Path,
        player: usize,
        id: &str,
    ) -> Result<usize> {
        self.load_heroes(xbox)?;
        let discs = self.discs.as_ref().ok_or("Character library unavailable")?;
        let library = &discs.library;
        let body = library.get(id).ok_or_else(|| {
            format!(
                "Connect the {} disc for player {}’s moveset.",
                Source::of(id).name(),
                player + 1
            )
        })?;
        let basis = discs.basis(id).ok_or("Missing character motion tables")?;
        let style = playstation::convert_style(library, body, &self.heroes, basis)?;
        let profile = style.hero as usize + 1;
        game.select_fighting_style(player, Some(Arc::new(style)))?;
        Ok(profile)
    }

    pub(super) fn dress(&self, game: &mut Game, slot: usize, id: &str) -> Result<()> {
        if !id.contains(':') {
            return game.set_player_body(slot, id);
        }
        let body = self
            .discs
            .as_ref()
            .and_then(|d| d.library.get(id))
            .ok_or_else(|| {
                format!(
                    "Connect the {} disc for player {}’s model.",
                    Source::of(id).name(),
                    slot + 1
                )
            })?;
        game.set_playstation_body(slot, id, &body.parts, &body.vram)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tenchu_rfd::{Pad, Tweaks, campaign::Hero, fixtures};

    #[test]
    #[ignore = "requires TENCHU_DISC, registered T2 JP and TENCHU_RFD_DISC"]
    fn connected_models_and_attacks_load_from_their_own_discs() -> Result<()> {
        let xbox = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let open = || {
            Game::open(
                crate::source::open_disc(&xbox)?,
                None,
                Box::new(fixtures::EndMovies),
            )
        };
        let mut cast = Cast::default();
        let mut menu = Menu::default();
        cast.load(&mut menu, true);
        assert!(menu.cast.status.is_empty(), "{}", menu.cast.status);
        for id in ["disc:0", "disc:1", "tenchu2-jp:tatumaru"] {
            assert!(menu.player_models.iter().any(|(key, _)| key == id), "{id}");
            assert!(menu.moveset_models.iter().any(|(key, _)| key == id), "{id}");
        }
        let mut dressed = open()?;
        fixtures::split_screen(&mut dressed, true)?;
        for (id, _) in super::super::menu::bodies(&dressed)?
            .iter()
            .skip(1)
            .chain(&menu.player_models)
        {
            let image = cast
                .preview(&dressed, &xbox, id)
                .map_err(|e| format!("{id}: {e}"))?;
            assert!(
                image
                    .pixels
                    .iter()
                    .any(|pixel| *pixel != egui::Color32::BLACK),
                "{id} was blank"
            );
        }
        for (id, _) in &menu.player_models {
            cast.dress(&mut dressed, 0, id)
                .map_err(|error| format!("{id}: {error}"))?;
            dressed.tick([Some(Pad::default()), Some(Pad::default()), None, None])?;
            assert_eq!(dressed.player_body(0), Some(id.as_str()));
        }
        println!("Loaded {} PS1 outfits", menu.player_models.len());
        let mut original = open()?;
        let mut game = open()?;
        for (id, _) in &menu.moveset_models {
            let index = cast
                .select_style(&mut game, &xbox, 0, id)
                .map_err(|error| format!("{id}: {error}"))?;
            assert!((1..=3).contains(&index));
        }
        println!("Loaded {} PS1 styles", menu.moveset_models.len());
        assert_eq!(cast.select_style(&mut game, &xbox, 0, "disc:0")?, 1);
        let config = Tweaks {
            movesets: [Some(Hero::Rikimaru as u32), Some(Hero::Ayame as u32)],
            ..Default::default()
        };
        for current in [&mut game, &mut original] {
            current.set_tweaks(config);
            fixtures::split_screen(current, true)?;
        }
        let mut changed = false;
        for tick in 0..125 {
            let pad = Pad {
                buttons: if tick % 25 == 10 { Pad::X } else { 0 },
                ..Default::default()
            };
            for current in [&mut original, &mut game] {
                current.tick([Some(pad), Some(pad), None, None])?;
            }
            for (a, b) in original.weapons().iter().zip(game.weapons()) {
                assert_eq!(a.player, b.player);
                if a.player == Some(1) {
                    assert_eq!(a.transform, b.transform);
                } else if a.player == Some(0) && a.swinging {
                    assert!(b.swinging);
                    changed |= a.transform != b.transform;
                }
            }
        }
        assert!(
            changed,
            "expected the borrowed attack to drive the live blade"
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires TENCHU_DISC and TENCHU_RFD_DISC"]
    fn borrowed_sword_power_reaches_a_guard_and_survives_rewind() -> Result<()> {
        let xbox = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut discs = Discs::default();
        discs.gaisen()?;
        let body = discs.library.get("disc:1").unwrap();
        let heroes = motions::load(&crate::source::open_disc(&xbox)?)?;
        let strike = discs
            .library
            .pick_move(body, tenchu_core::ids::MOT_ATTACK)
            .unwrap();
        let power = discs.library.melee_clips[&strike.clip.id].power as u16;
        let trial = |factor| -> Result<f32> {
            let mut style = playstation::convert_style(
                &discs.library,
                body,
                &heroes,
                discs.basis(&body.id).unwrap(),
            )?;
            let opening = style.motions.iter_mut().find(|m| m.action == 0x74).unwrap();
            assert_eq!(opening.power, Some(power));
            opening.power = Some(power * factor);
            let mut game = Game::open(
                crate::source::open_disc(&xbox)?,
                None,
                Box::new(fixtures::EndMovies),
            )?;
            game.select_fighting_style(0, Some(Arc::new(style)))?;
            game.set_tweaks(Tweaks {
                movesets: [Some(Hero::Ayame as u32), None],
                ..Default::default()
            });
            game.set_playstation_body(0, &body.id, &body.parts, &body.vram)?;
            fixtures::story(&mut game, true, |_| Ok(()))?;
            let guard = |g: &Game, slot| *g.actors().iter().find(|a| a.slot == slot).unwrap();
            let [x, y, z] = guard(&game, 3).position;
            let angle = game.state().players[0].heading;
            game.move_player(0, [x + angle.sin() * 230., y, z + angle.cos() * 230.])?;
            for tick in 0..96 {
                let pad = Pad {
                    buttons: if tick == 85 { Pad::X } else { 0 },
                    ..Pad::default()
                };
                game.tick([Some(pad), None, None, None])?;
            }
            game.move_actor(3, [6120., y, -19700.])?;
            game.move_actor(5, [4010., y, -19902.])?;
            game.select_fighting_style(0, None)?;
            let mut out = crate::rewind::Recorder::default();
            out.begin();
            game.capture(&mut out)?;
            let checkpoint = out.finish()?;
            let finish = |game: &mut Game| -> Result<Vec<_>> {
                let mut frames = Vec::new();
                for tick in 96..108 {
                    let pad = Pad {
                        buttons: if tick == 96 { Pad::X } else { 0 },
                        ..Pad::default()
                    };
                    game.tick([Some(pad), None, None, None])?;
                    let sword = game.weapons().iter().find(|w| w.player == Some(0)).unwrap();
                    frames.push((
                        game.state().players[0].animation,
                        guard(game, 5).health,
                        sword.swinging,
                        sword.transform,
                    ));
                }
                Ok(frames)
            };
            let run = finish(&mut game)?;
            assert!(
                run.iter()
                    .any(|&(action, hp, swinging, _)| action == 0x74 && hp < 35. && swinging)
            );
            game.restore(checkpoint.decode()?)?;
            assert_eq!(game.player_body(0), Some("disc:1"));
            assert_eq!(finish(&mut game)?, run);
            Ok(35. - run.last().unwrap().1)
        };
        let single = trial(1u16)?;
        let double = trial(2u16)?;
        assert!(
            single > 0. && (2. * single - double).abs() < 0.0001,
            "{single} / {double}"
        );
        Ok(())
    }
}
