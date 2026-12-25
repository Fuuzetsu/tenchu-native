use super::*;

fn preview_name(mission: u32, hero: u32) -> Option<String> {
    const MISSIONS: [[&str; 11]; 3] = [
        [
            "etigo", "gou", "dou", "hai", "manome", "karakuri", "haka", "buke", "chi", "dai",
            "tenrai",
        ],
        [
            "chi", "etigo", "gou", "haka", "buke", "hai", "manome", "karakuri", "dai", "dou",
            "tenrai",
        ],
        [
            "etigo", "gou", "buke", "hai", "dai", "dou", "haka", "manome", "", "", "",
        ],
    ];
    if mission == 12 {
        return Some("TP_riki_sf_E.con".into());
    }
    if mission > 12 {
        return None;
    }
    let hero = hero.min(if mission >= 8 { 1 } else { 2 }) as usize;
    let label = MISSIONS[hero][mission.min(10) as usize];
    Some(format!(
        "TP_{}_{label}_E.con",
        ["riki", "aya", "tetu"][hero]
    ))
}

impl<S: ReadAt> Loader<'_, '_, S> {
    pub(super) fn startup(&mut self) -> Result<bool> {
        match self.load.phase {
            0 => {
                if self.group("always_font_E.con")? {
                    self.flags(0, 0x1000000)?;
                    self.load.phase = 1;
                }
            }
            1 => self.texture("items.con")?,
            2 => self.slot(93, LEGACY)?,
            3 => self.slot(94, LEGACY)?,
            4 => self.texture("system.con")?,
            5 => self.texture("ESRB.con")?,
            6 => {
                self.flags(0x1800000, 0)?;
                return Ok(true);
            }
            _ => return Err("Invalid RFD startup phase".into()),
        }
        Ok(false)
    }

    pub(super) fn demonstration(&mut self) -> Result<bool> {
        const SLOTS: [u32; 13] = [32, 33, 34, 36, 47, 0, 87, 86, 85, 92, 88, 89, 90];
        let hero = *[2, 6, 9]
            .get(self.src.models.layout as usize)
            .ok_or("Invalid RFD demo character")?;
        match self.load.phase {
            0 | 15 => self.load.phase += 1,
            1 => {
                self.load.phase += 1;
                self.load.part = 0;
            }
            7 => self.slot(hero, 0)?,
            8 if hero == 6 => self.load.phase += 1,
            i @ 2..=14 => self.slot(SLOTS[i as usize - 2], 0)?,
            16 | 17 | 100 => return Ok(true),
            _ => return Err("Invalid RFD demonstration phase".into()),
        }
        Ok(false)
    }

    pub(super) fn selection(&mut self) -> Result<bool> {
        if self.load.phase == 0 {
            self.load.loaded = 1;
            self.load.phase = 1;
        }
        if self.load.phase == 2 {
            self.load.phase = 3;
        }
        match self.load.phase {
            1 => {
                if self.load.loaded != 0 {
                    self.texture("chr_sel_effect.con")?;
                }
            }
            3..=5 => {
                let slot = [2, 6, 9][self.load.phase as usize - 3];
                let source = match slot {
                    2 if self.src.models.flags & 1 == 0 => 1,
                    9 if self.src.models.language == 0 => 8,
                    _ => slot,
                };
                let loaded = self.model(source, slot, 0x100)?;
                self.advance(loaded);
            }
            6 => self.load.phase += 1,
            7 | 100 => return Ok(true),
            _ => return Err("Invalid RFD character menu phase".into()),
        }
        Ok(false)
    }

    pub(super) fn preview_file(&self) -> Option<String> {
        preview_name(self.src.mission, self.src.models.layout)
    }

    pub(super) fn preview(&mut self) -> Result<bool> {
        match self.load.phase {
            0..=2 => {
                if self.load.phase == 0 {
                    self.load.loaded = 1;
                }
                self.load.phase = 2;
                if let Some(path) = self.preview_file() {
                    self.texture(&path)?;
                }
            }
            3 => self.load.phase = 100,
            100 => return Ok(true),
            _ => return Err("Invalid RFD preview phase".into()),
        }
        Ok(false)
    }

    pub(super) fn multi(&mut self) -> Result<bool> {
        let special = self.load.scene == 16;
        let stage = self.src.stage;
        match self.load.phase {
            0 | 1 => {
                if self.load.phase == 0 {
                    self.load.loaded = 1;
                    self.load.phase = 1;
                }
                if self.load.loaded != 0 {
                    self.texture(&format!("multi_texture_ST1{}.con", stage % 10))?;
                }
            }
            2 => {
                self.load.loaded = 1;
                if self.src.models.online == 0 {
                    self.texture("multi_moji_E.con")?;
                } else {
                    self.load.phase += 1;
                }
                if special {
                    self.load.part = 0;
                }
            }
            3 => {
                if self.load.loaded != 0 {
                    if self.load.scene == 15 {
                        self.texture("joint_stealth.con")?;
                    } else {
                        self.load.phase += 1;
                    }
                }
            }
            4 | 5 => {
                if self.load.phase == 4 {
                    let data = &self.host.files.resources;
                    let players = [self.src.models.layout, self.src.other];
                    self.host.loading.movesets = Default::default();
                    for (i, &player) in players.iter().enumerate() {
                        let tools = &self.host.tools;
                        let selection = tools.roster[i].map(u32::from).or(tools.tweaks.movesets[i]);
                        self.host.files.rig.styles[i].prepare(selection);
                        self.host.loading.movesets[i] = Swap::new(player, selection);
                    }
                    let [first, second] = std::array::from_fn(|i| {
                        self.host.loading.movesets[i].map_or(players[i], |m| u32::from(m.fighter))
                    });
                    let players = merge(data.fighter(first), data.fighter(second));
                    self.host.loading.merged = merge(data.multiplayer(stage)?, &players);
                    // A player can share a motion-only slot with a later
                    // opponent. Load both parts before anyone starts using it.
                    if special && self.host.tools.waves.is_none() {
                        for entry in &mut self.host.loading.merged {
                            if data.pairs.iter().flatten().any(|&id| id == entry[0] as i16) {
                                entry[1] &= !(OMIT_MESH | OMIT_MOTION) as u16;
                            }
                        }
                    }
                    if special && let Some(active) = &self.host.tools.waves {
                        // Keep shared banks resident across rounds, including duplicate enemies
                        // and models also needed by a player.
                        for wave in &active.mission.waves {
                            for enemy in &wave.enemies {
                                for &slot in enemy.profile()?.slots {
                                    self.host.loading.add_fighter(&[[slot, 0]]);
                                }
                            }
                        }
                    }
                    if let Some(arena) = &self.host.tools.arena {
                        for &fighter in &arena.config.fighters[2..] {
                            self.host
                                .loading
                                .add_fighter(data.fighter(u32::from(fighter)));
                        }
                    }
                    let settings = &self.host.tools.tweaks.sheathing;
                    self.host.loading.execution = self.host.tools.tweaks.execution_animations;
                    if let Some(hero) = self.host.loading.execution {
                        self.host.loading.add_fighter(data.fighter(hero as u32));
                    }
                    self.host.loading.unarmed = settings.enabled && settings.unarmed;
                    if self.host.loading.unarmed {
                        self.host.loading.add_fists();
                    }
                    self.reset_list(5);
                }
                self.list(
                    self.host
                        .loading
                        .merged
                        .get(self.load.index as usize)
                        .copied(),
                )?;
            }
            6 if !special || self.host.tools.waves.is_some() => return Ok(true),
            6..=10 => {
                self.load.phase = self.load.phase.max(7);
                let i = usize::from(self.load.phase - 7);
                let slot = self.host.files.resources.pairs[i / 2][i % 2];
                if slot < 0 {
                    self.load.phase += 1;
                } else {
                    self.slot(slot as u32, 0)?;
                }
            }
            11 | 100 => return Ok(true),
            _ => return Err("Invalid RFD multiplayer phase".into()),
        }
        Ok(false)
    }

    pub(super) fn release_multi(&mut self, index: u32) -> Result<()> {
        if index == 16 && self.host.tools.waves.is_none() {
            self.drop_slots(
                self.host
                    .files
                    .resources
                    .pairs
                    .into_iter()
                    .flatten()
                    .filter_map(|id| u32::try_from(id).ok()),
            )?;
        }
        let name = format!("multi_texture_ST1{}.con", self.src.stage % 10);
        self.host.release_group(self.ram, &name)?;
        if self.src.models.online == 0 {
            self.host.release_group(self.ram, "multi_moji_E.con")?;
        }
        // Cooperative release deliberately retains the joint stealth texture.
        self.host.loading.movesets = Default::default();
        self.host.loading.unarmed = false;
        self.host.loading.execution = None;
        let merged = std::mem::take(&mut self.host.loading.merged);
        self.drop_list(merged)
    }

    pub(super) fn pair(&mut self) -> Result<bool> {
        let i = usize::from(self.load.scene);
        let pairs = self.host.files.resources.pairs;
        match self.load.phase {
            0 => {
                if i >= 2 {
                    let [first, second] = pairs[i - 2];
                    // Never retire a player bank along with a defeated pair.
                    let retire = [first, second].map(|id| {
                        id >= 0 && !self.host.loading.merged.iter().any(|v| v[0] as i16 == id)
                    });
                    if retire[0] {
                        self.drop_slots([first as u32])?;
                    }
                    let keep = second == 3
                        && self.src.models.flags & 1 == 0
                        && self
                            .ram
                            .read::<u32>(self.src.models.slots + 2 * slots::SIZE)?
                            != 0;
                    if retire[1] && !keep {
                        self.drop_slots([second as u32])?;
                    }
                }
                self.load.phase = 1;
                self.flags(0, 0x1000000)?;
            }
            phase @ 1..=2 => {
                let slot = pairs[i][phase as usize - 1];
                if slot < 0 || self.model(slot as u32, slot as u32, 0)? {
                    self.load.phase += 1;
                    if phase == 2 {
                        self.flags(0x1800000, 0)?;
                    }
                }
            }
            3 => return Ok(true),
            _ => return Err("Invalid RFD replacement phase".into()),
        }
        Ok(false)
    }
}
