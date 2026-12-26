//! These reads run on scheduler polls. Empty phases and fallthroughs
//! determine the first tick on which the waiting mission can resume.
use super::*;

fn loading_art(stage: u32, hero: u32) -> Option<String> {
    match stage {
        0..=9 | 29 | 30 => {
            let hero = hero.min(if matches!(stage, 1 | 7..=9) { 1 } else { 2 });
            let name = ["riki", "aya", "tetu"][hero as usize];
            Some(format!("LOADMS_{name}_{stage:02}_E.con"))
        }
        20..=25 => {
            let i = [4, 5, 3, 0, 1, 2][(stage - 20) as usize];
            Some(format!("MALTI_LOADMS_{i:02}_E.con"))
        }
        _ => None,
    }
}

impl Sources {
    fn characters(&self, stage: u32) -> Option<String> {
        let hero = self.models.layout;
        let name = ["riki", "aya", "tetu"][hero.min(2) as usize];
        Some(match stage {
            0 if hero == 0 && matches!(self.stage, 16 | 28) => {
                format!("ST{}_{name}_E.con", self.stage)
            }
            1 | 7..=9 if hero >= 2 => return None,
            8 | 9 => {
                let version = if self.ending[hero as usize] == 1 {
                    'a'
                } else {
                    'b'
                };
                format!("ST{stage:02}_{name}_{version}_E.con")
            }
            17 | 26 => format!("ST{stage}_riki.con"),
            _ => format!("ST{stage:02}_{name}_E.con"),
        })
    }

    fn extra(&self, stage: u32) -> Option<&'static str> {
        match (stage, self.models.layout) {
            (5, 0) => Some("ST05_riki_sentaku_E.con"),
            (7, 1) => Some("ST07_aya_sentaku_E.con"),
            _ => None,
        }
    }
}

impl<S: ReadAt> Loader<'_, '_, S> {
    pub(super) fn common(&mut self) -> Result<bool> {
        let s = self.src;
        let stage = s.stage;
        let split = s.models.split != 0;
        if self.load.phase == 0 {
            let (name, size) = if stage >= 29 {
                (r"\ARC\PAUSE_X.BIN;1", 0x800)
            } else {
                (r"\ARC\AL0000.BIN;1", 0x6000)
            };
            self.load.buffer = self.host.pool.buffer(self.ram, size)?;
            self.load.loaded = 0;
            self.load.part = 0;
            self.host.files.start_read(
                self.ram,
                &mut self.host.pool,
                &mut self.host.tasks,
                name,
                [self.load.buffer, size, self.task + 0x36],
                s.file_read,
            )?;
            self.load.phase = 1;
        }
        match self.load.phase {
            1 => {
                if self.load.loaded != 0 {
                    self.texture("always.con")?;
                }
            }
            2 => self.texture("always1_E.con")?,
            3 => {
                self.ram.write(s.message, &[0xff, 0xfe])?;
                if !split && stage <= 9 || matches!(stage, 29 | 30) {
                    let offset = self.host.files.resources.message(
                        stage,
                        s.models.layout,
                        s.models.language,
                    )?;
                    let bytes = self.ram.read::<[u8; 256]>(self.load.buffer + offset)?;
                    self.ram.write(s.message, &bytes)?;
                }
                self.host.pool.release(self.load.buffer);
                self.load.phase += 1;
            }
            4 => {
                if self.group("always2_E.con")? {
                    self.load.phase = if !split && (stage <= 9 || matches!(stage, 29 | 30)) {
                        5
                    } else if (20..=25).contains(&stage) {
                        6
                    } else {
                        10
                    };
                }
            }
            5 | 6 => {
                let name = loading_art(stage, s.models.layout).ok_or("Invalid RFD loading art")?;
                if self.group(&name)? {
                    self.load.phase = 10;
                }
            }
            i @ 10..=16 => self.slot(74 + u32::from(i), 0)?,
            17..=19 => self.load.phase += 1,
            20 => {
                if stage == u32::from(crate::extra::STAGE) {
                    self.host.load_extra_patrols(self.ram, s.enemies)?;
                    self.load.phase = 21;
                    return Ok(false);
                }
                let ready = self.host.load_patrols(
                    self.ram,
                    s.enemies,
                    s.reader,
                    [stage, s.models.layout, s.layout],
                    s.fixed,
                )?;
                self.advance(ready);
            }
            21 => self.load.phase = 100,
            100 => {
                self.ram.write(s.ready, bytes_of(&1u16))?;
                return Ok(true);
            }
            _ => return Err("Invalid RFD common resource phase".into()),
        }
        Ok(false)
    }

    pub(super) fn release_common(&mut self) -> Result<()> {
        let s = self.src;
        self.host.release_patrols(self.ram, s.enemies)?;
        for group in ["always.con", "always1_E.con", "always2_E.con"] {
            self.host.release_group(self.ram, group)?;
        }
        if (s.models.split == 0 || (20..=25).contains(&s.stage))
            && let Some(art) = loading_art(s.stage, s.models.layout)
        {
            self.host.release_group(self.ram, &art)?;
        }
        legacy::release_stage(self.host, self.ram, s.props)?;
        cloth::stage::release(self.host, self.ram, s.cloth, s.count)?;
        self.host.loading.props_ready = false;
        Ok(())
    }

    fn props(&mut self) -> Result<bool> {
        if self.host.loading.props_ready {
            return Ok(true);
        }
        let s = self.src;
        if legacy::load_prop(
            self.host,
            self.ram,
            s.stage,
            s.props,
            s.models.cache.device,
            s.paths,
        )? {
            return Ok(false);
        }
        if cloth::stage::load(self.host, self.ram, s.stage, s.cloth, s.count)? {
            return Ok(false);
        }
        self.host.loading.props_ready = true;
        Ok(true)
    }

    fn characters(&mut self, stage: u32) -> Result<()> {
        if let Some(name) = self.src.characters(stage) {
            self.texture(&name)?;
        } else if matches!(stage, 1 | 8) {
            self.load.phase += 1;
        }
        Ok(())
    }

    fn maps(&mut self, stage: u32) -> Result<()> {
        if self.group(&format!("mapobj{stage:02}.con"))? {
            self.load.phase += 1;
            if matches!(stage, 5..=9 | 17 | 26) {
                self.load.part = 0;
            }
            if matches!(stage, 8 | 9 | 26) {
                self.load.index = 0;
            }
        }
        Ok(())
    }

    fn extra(&mut self, stage: u32) -> Result<()> {
        if let Some(group) = self.src.extra(stage) {
            self.texture(group)?;
        } else {
            self.load.phase += 1;
        }
        Ok(())
    }

    fn story_models(&mut self) -> Result<()> {
        let data = &self.host.files.resources;
        let models = data.models(self.src.stage, self.src.models.layout)?;
        let active = &mut self.host.loading;
        let list = if active.movesets[0].is_some()
            || active.unarmed
            || active.execution.is_some()
            || self.host.tools.arena.is_some()
        {
            &active.merged
        } else {
            models
        };
        let request = list.get(self.load.index as usize).copied();
        self.list(request)
    }

    fn bamboo(&mut self, index: u32) -> Result<()> {
        let s = self.src;
        for i in 3 * index..3 * index + 3 {
            let file = self.host.files.regions.breakables.bamboo[i as usize];
            let path = self.ram.read(s.paths + file * 4)?;
            appearance::actor(
                self.host,
                self.ram,
                op::InitFileProp,
                [
                    s.bamboo + appearance::STRIDE * i,
                    s.models.cache.device,
                    path,
                    1,
                ],
            )?;
        }
        self.load.phase += 1;
        Ok(())
    }

    fn bell(&mut self, index: u32) -> Result<()> {
        let s = self.src;
        let file = [475, 476, 474][index as usize];
        let path = self.ram.read(s.paths + file * 4)?;
        legacy::open(
            self.host,
            self.ram,
            [
                s.bells + index * legacy::STRIDE,
                s.models.cache.device,
                path,
                1,
            ],
        )?;
        self.load.phase = if index == 2 { 100 } else { self.load.phase + 1 };
        Ok(())
    }

    pub(super) fn story(&mut self) -> Result<bool> {
        let stage = stage_id(u32::from(self.load.scene));
        let l = &mut self.load;
        if l.phase == 0 {
            let active = &mut self.host.loading;
            let selection =
                if self.src.models.layout < 3 && matches!(self.src.stage, 0..=9 | 17 | 29 | 30) {
                    self.host.tools.tweaks.movesets[0]
                } else {
                    None
                };
            active.movesets = Default::default();
            active.movesets[0] = Swap::new(self.src.models.layout, selection);
            self.host.files.rig.styles[0].prepare(selection);
            let settings = &self.host.tools.tweaks.sheathing;
            active.execution = self
                .host
                .tools
                .tweaks
                .execution_animations
                .filter(|_| matches!(self.src.stage,0..=9|17|26|28..=30));
            active.unarmed = settings.enabled
                && settings.unarmed
                && matches!(self.src.stage,0..=9|17|26|28..=30);
            if active.movesets[0].is_some()
                || active.unarmed
                || active.execution.is_some()
                || self.host.tools.arena.is_some()
            {
                // A story scene may already request just the guest mesh for a
                // cutscene. Preserve its slot order and request its motion too.
                let data = &self.host.files.resources;
                active
                    .merged
                    .clone_from(data.models(self.src.stage, self.src.models.layout)?);
                if let Some(swap) = active.movesets[0] {
                    active.add_fighter(data.fighter(swap.fighter.into()));
                }
                if let Some(hero) = active.execution {
                    active.add_fighter(data.fighter(hero as u32));
                }
                if active.unarmed {
                    active.add_fists();
                }
                if let Some(arena) = &self.host.tools.arena {
                    for &fighter in &arena.config.fighters[1..] {
                        active.add_fighter(data.fighter(u32::from(fighter)));
                    }
                }
            }

            if active.movesets[0].is_some_and(|swap| swap.fighter > 2)
                || self
                    .host
                    .tools
                    .arena
                    .as_ref()
                    .is_some_and(|a| a.config.fighters.iter().any(|&id| id > 2))
            {
                // Versus loads the bow, polearm and shared switch motions
                // with the stage. A story map can omit any of the three.
                active.add_fighter(&[33, 34, 101].map(|bank| [bank, BORROWED_MOTION]));
            }
            l.loaded = 1;
            l.phase = 1;
            if matches!(stage, 2 | 4..=6 | 26) {
                return Ok(false);
            }
        }
        if l.phase == 1 {
            if l.loaded == 0 {
                return Ok(false);
            }
            match stage {
                3..=5 | 8 => {
                    l.phase = 2;
                    return Ok(false);
                }
                17 | 29 | 30 => l.phase = 2,
                26 => {
                    l.part = 0;
                    l.phase = 2;
                }
                _ => {}
            }
        }
        match (stage, l.phase) {
            (_, 100)
            | (0 | 4 | 6, 10)
            | (1, 60)
            | (2, 8)
            | (3 | 8 | 17, 9)
            | (5, 11)
            | (7, 13)
            | (9, 12)
            | (26 | 29, 6) => return Ok(true),
            (0..=2 | 6 | 7 | 9, 1) | (3..=5 | 8 | 17 | 26, 2) | (29 | 30, 4) => {
                self.characters(stage)?
            }
            (0..=8, 4) | (9, 6) | (17 | 26 | 29 | 30, 3) => self.maps(stage)?,
            (0, 2) => l.phase = 4,
            (2 | 6 | 8 | 9, 3) => {
                l.phase += 1;
                l.part = 0;
            }
            (0 | 6, 5..=7) | (4, 7) => self.reset_list(8),
            (1 | 8, 5 | 6) | (3, 6) | (17, 4..=6) => self.reset_list(7),
            (2, 5) => self.reset_list(6),
            (4 | 5, 5 | 6) => l.phase = 7,
            (5, 7) => self.extra(stage)?,
            (7, 5 | 6) => {
                l.phase = 6;
                self.extra(stage)?;
            }
            (5, 8) | (9, 7 | 8) => self.reset_list(9),
            (7, 10) => self.reset_list(11),
            (0 | 4 | 6, 8)
            | (1 | 3 | 8 | 17, 7)
            | (2, 6)
            | (5 | 9, 9)
            | (7, 11)
            | (26, 4)
            | (29 | 30, 2) => self.story_models()?,
            (0 | 4 | 6, 9)
            | (1 | 3 | 8 | 17, 8)
            | (2, 7)
            | (5, 10)
            | (7, 12)
            | (9, 11)
            | (26 | 29 | 30, 5) => {
                if self.props()? {
                    self.load.phase = if stage == 30 { 50 } else { self.load.phase + 1 };
                }
            }
            (1, 9) => l.phase = 50,
            (1, i @ 50..=59) => self.bamboo(u32::from(i - 50))?,
            (30, i @ 50..=52) => self.bell(u32::from(i - 50))?,
            (0 | 1 | 7, 3)
            | (1 | 2 | 6 | 7 | 9, 2)
            | (3, 3 | 5)
            | (4 | 5, 3)
            | (7, 7..=9)
            | (9, 4 | 5 | 10) => l.phase += 1,
            _ => {
                return Err(format!(
                    "Invalid RFD stage {stage} resource phase {}",
                    l.phase
                ));
            }
        }
        Ok(false)
    }

    pub(super) fn release_story(&mut self, index: u32) -> Result<()> {
        let s = self.src;
        let stage = stage_id(index);
        let map = format!("mapobj{stage:02}.con");
        let first = matches!(stage, 9 | 26 | 29 | 30);
        if first {
            self.host.release_group(self.ram, &map)?;
        }
        let list = if self.host.loading.movesets[0].is_some()
            || self.host.loading.unarmed
            || self.host.loading.execution.is_some()
            || self.host.tools.arena.is_some()
        {
            std::mem::take(&mut self.host.loading.merged)
        } else {
            self.host
                .files
                .resources
                .models(s.stage, s.models.layout)?
                .clone()
        };
        self.host.loading.movesets = Default::default();
        self.host.loading.unarmed = false;
        self.host.loading.execution = None;
        self.drop_list(list)?;
        match stage {
            1 => {
                for i in 0..30 {
                    appearance::actor(
                        self.host,
                        self.ram,
                        op::DropAppearance,
                        [
                            s.bamboo + i * appearance::STRIDE,
                            s.models.cache.cloth,
                            0,
                            0,
                        ],
                    )?;
                }
            }
            7 => {
                for i in 0..s.block_count {
                    self.host.pool.free(self.ram, s.blocks + i * 4)?;
                }
            }
            9 => {
                if let Some(pair) = self.host.files.resources.swap.get(s.models.layout as usize) {
                    self.drop_list(pair[1].clone())?;
                }
                self.drop_slots([100])?;
                for handle in s.objects {
                    self.host.pool.free(self.ram, handle)?;
                }
            }
            30 => {
                for i in 0..3 {
                    legacy::request(
                        self.host,
                        self.ram,
                        op::CloseLegacy,
                        [s.bells + i * legacy::STRIDE, 0, 0, 0],
                    )?;
                }
            }
            _ => {}
        }
        if !first {
            self.host.release_group(self.ram, &map)?;
        }
        if let Some(name) = s.characters(stage) {
            self.host.release_group(self.ram, &name)?;
        }
        if let Some(extra) = s.extra(stage) {
            self.host.release_group(self.ram, extra)?;
        }
        Ok(())
    }

    pub(super) fn start_swap(&mut self, ready: u32, callback: u32) -> Result<()> {
        let hero = self.src.models.layout;
        if hero >= 2 {
            return self.ram.write(ready, &[1]);
        }
        start(self.host, self.ram, hero, ready, callback, *b"E-Re")?;
        self.ram.write(ready, &[0])?;
        let data = &self.host.files.resources;
        let mut retired = data.swap[hero as usize][0].clone();
        // Keep any banks the players still use after the boss transition.
        let guests = self.host.loading.movesets[0]
            .map(|s| s.fighter)
            .into_iter()
            .chain(
                self.host
                    .tools
                    .arena
                    .iter()
                    .flat_map(|a| a.config.fighters.iter().skip(1).copied()),
            );
        for id in guests {
            let needed = data.fighter(id.into());
            retired.retain(|v| !needed.iter().any(|slot| slot[0] == v[0]));
        }
        self.drop_list(retired)?;
        self.drop_slots([100])
    }

    pub(super) fn swap(&mut self) -> Result<bool> {
        if self.load.phase == 1 {
            return Ok(true);
        }
        if let Some(lists) = self
            .host
            .files
            .resources
            .swap
            .get(self.src.models.layout as usize)
        {
            self.list(lists[1].get(self.load.index as usize).copied())?;
        }
        Ok(false)
    }
}

fn stage_id(scene: u32) -> u32 {
    match scene {
        2..=11 => scene - 2,
        13 => 17,
        17 => 26,
        21 | 22 => scene + 8,
        _ => unreachable!(),
    }
}
