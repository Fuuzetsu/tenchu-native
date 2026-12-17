use super::*;

impl Library {
    pub fn load_demo(&mut self, disc: &tenchu_assets::disc::Disc<impl ReadAt>) -> Result<()> {
        for source in tenchu_assets::tenchu1::Resources::open(disc)?.demo_bodies()? {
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
        Ok(())
    }
}
