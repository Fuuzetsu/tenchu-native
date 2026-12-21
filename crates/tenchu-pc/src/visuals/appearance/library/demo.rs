use super::*;

impl Library {
    pub fn load_demo(&mut self, disc: &tenchu_assets::disc::Disc<impl ReadAt>) -> Result<()> {
        let resources = tenchu_assets::tenchu1::Resources::open(disc)?;
        let actors = resources.demo_bodies()?;
        let vram = actors.first().ok_or("Missing demo actors")?.vram.clone();
        let definitions = resources.demo_characters()?;
        for source in actors {
            let character = source.character;
            let id = format!("demo:{}", character.kind);
            if self.aliases.contains_key(&id) {
                continue;
            }
            tenchu_core::motion::Pose::new(&source.parts)?;
            let idle = idle(&character.motions, &[], &source.clips);
            let name = match character.kind {
                0x82 => "TUZI · unused town boss (demo)",
                0x60 => "KIMEN13 · Mei-Oh guard (demo)",
                0x61 => "ONIKERAI · gold Mei-Oh guard (demo)",
                _ => "ONIKUNO · Mei-Oh guard (demo)",
            };
            let index = self.bodies.len();
            self.aliases.insert(id.clone(), index);
            self.bodies.push(Body {
                id,
                name: name.into(),
                resource: format!("demo/actors/{}", character.model),
                parts: source.parts,
                vram: source.vram,
                character: Some(character),
                imported_moveset: None,
                clips: source.clips,
                idle,
                think: source.think,
                voice: None,
                voice_set: None,
                equipment: None,
                #[cfg(not(target_arch = "wasm32"))]
                native: None,
            });
        }
        // The remaining MAD files supply appearances. Several have no corresponding
        // actor or placement, so never infer a playable style from a matching name.
        for name in resources.demo_models() {
            let id = definitions
                .iter()
                .find(|c| c.model == name)
                .map_or_else(|| format!("demo:{name}"), |c| format!("demo:{}", c.kind));
            if self.aliases.contains_key(&id) {
                continue;
            }
            let parts = model::archive(&resources.asset(&format!("HUMAN/{name}.MAD"))?)?;
            tenchu_core::motion::Pose::new(&parts)?;
            let texture = if matches!(name, "RIKIMARU" | "AYAME") {
                let mut own = (*vram).clone();
                own.upload_tpd(&resources.asset(&format!("HUMAN/{name}.TPD"))?)?;
                Arc::new(own)
            } else {
                vram.clone()
            };
            self.aliases.insert(id.clone(), self.bodies.len());
            self.bodies.push(Body {
                id,
                name: format!("{} (demo)", label(name)),
                resource: format!("demo/actors/{name}"),
                parts,
                vram: texture,
                character: None,
                imported_moveset: None,
                clips: Arc::default(),
                idle: None,
                think: 0,
                voice: None,
                voice_set: None,
                equipment: None,
                #[cfg(not(target_arch = "wasm32"))]
                native: None,
            });
        }
        Ok(())
    }
}
