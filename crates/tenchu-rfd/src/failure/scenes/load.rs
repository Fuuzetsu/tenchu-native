use super::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Track {
    pub(super) camera: u32,
    pub(super) motion: u32,
    eyes: u32,
    targets: u32,
    remaining: u32,
    light: u32,
}

impl<S: ReadAt> Tick<'_, '_, S> {
    pub(super) fn load_rikimaru(&mut self, scene: &mut Scene) -> Result<u32> {
        let lang = self.frame.language as usize;
        let base = self.task + 64;
        match scene.phase {
            0 | 3 | 6 => {
                let index = scene.phase / 3;
                if index == 2
                    && !self
                        .host
                        .load_group(self.ram, "gameover_riki_E.con", false)?
                {
                    return Ok(0);
                }
                scene.loaded = 0;
                let file = if index == 2 { 2 + lang } else { index as usize };
                let size = self.host.files.hud.defeat.rikimaru[file]
                    .1
                    .next_multiple_of(2048);
                self.host
                    .pool
                    .allocate(self.ram, base + u32::from(index) * 4, size)?;
            }
            1 | 4 => scene.loaded = 1,
            2 | 5 | 8 if scene.loaded == 0 => return Ok(0),
            7 => {
                let (path, size) = &self.host.files.hud.defeat.rikimaru[2 + lang];
                let archive = self.ram.read(base + 8)?;
                self.host.files.read_results(
                    self.ram,
                    &path.clone(),
                    archive,
                    [0, size.next_multiple_of(2048)],
                    self.task + 34,
                )?;
            }
            // The three texture page hooks are inert in this build, but
            // each still consumes one loading tick.
            11 => {
                scene.phase = 20;
                return Ok(0);
            }
            20 => {
                let shot = self.start_orbit()?;
                self.start_leaves(shot)?;
                let bg = self.child(5, *b"Govr", 16, 472)?;
                self.ram.write(bg + 40, bytes_of(&self.task))?;
                self.message(200)?;
                self.ram.write(self.frame.camera + 20, bytes_of(&0f32))?;
                bits(self.ram, self.frame.signals, 1, 0)?;
                self.reveal(scene, 120)?;
                scene.delay = 60;
                return Ok(shot);
            }
            _ => {}
        }
        scene.phase += 1;
        Ok(0)
    }

    pub(super) fn load_ayame(&mut self, scene: &mut Scene) -> Result<u32> {
        match scene.phase {
            0 => {
                self.host.request(self.ram, op::ResetLights, [0; 4])?;
                self.host
                    .request(self.ram, op::LoadLighting, [32, 0, 0, 0])?;
                scene.phase += 1;
            }
            1 if self.host.load_group(self.ram, "gameover2.con", false)? => scene.phase = 2,
            2 if self
                .host
                .load_group(self.ram, "gameover_aya_E.con", false)? =>
            {
                scene.phase = 3
            }
            3 => scene.phase = 4,
            4 => {
                self.start_water()?;
                self.message(230)?;
                self.start_flowers()?;
                self.reveal(scene, 20)?;
            }
            _ => {}
        }
        Ok(0)
    }

    fn setup_track(&mut self, lang: usize) -> Result<()> {
        let archive = self.ram.read(self.task + 64)?;
        let entries = self.host.files.hud.defeat.entries[lang];
        let camera = unpack(self.ram, &mut self.host.pool, archive, entries[0])?;
        let remaining = self.ram.read::<u32>(camera)?;
        let span = remaining
            .checked_mul(16)
            .filter(|n| *n <= entries[0][2].saturating_sub(16) / 3)
            .ok_or("Invalid RFD feather camera length")?;
        let eyes = camera + 16;
        let targets = eyes + span;
        let motion = unpack(self.ram, &mut self.host.pool, archive, entries[2])?;
        bits(self.ram, motion, 0, 0x80000000)?;
        let page = unpack(self.ram, &mut self.host.pool, archive, entries[8])?;
        self.host.pool.release(page);
        self.ram
            .write(self.task + 56, bytes_of(&[-2390f32, -2274., 8600., 1.]))?;
        self.ram.write(
            self.task + 72,
            bytes_of(&Track {
                camera,
                motion,
                eyes,
                targets,
                remaining,
                light: 0,
            }),
        )?;
        self.message(400)?;
        for track in 2..=6 {
            let bird = self.child(7, *b"Crow", 32, 456)?;
            self.ram
                .write(bird + 32, bytes_of(&[self.task, 0, track]))?;
        }
        let feather = self.child(8, *b"Feat", 32, 880)?;
        let mesh = unpack(self.ram, &mut self.host.pool, archive, entries[3])?;
        let texture = unpack(self.ram, &mut self.host.pool, archive, entries[4])?;
        self.ram.write(
            feather + 32,
            bytes_of(&[self.task, targets + span, 0, mesh, texture]),
        )?;
        self.host.pool.release(archive);
        self.ram.write(self.frame.camera + 80, bytes_of(&800f32))
    }

    fn close_mesh(&mut self, mesh: u32) -> Result<()> {
        self.ram.write(mesh + 12, b"stg_model\\gameover3\\\0")?;
        self.host
            .request(self.ram, op::CloseArea, [mesh, 0, 0, 0])?;
        Ok(())
    }

    pub(super) fn load_tesshu(&mut self, scene: &mut Scene) -> Result<u32> {
        let b = self.frame;
        let lang = b.language as usize;
        if scene.phase == 0 {
            let (path, size) = self.host.files.hud.defeat.tesshu[lang].clone();
            let archive = self.host.pool.buffer(self.ram, size)?;
            self.ram.write(self.task + 64, bytes_of(&archive))?;
            self.host.files.start_read(
                self.ram,
                &mut self.host.pool,
                &mut self.host.tasks,
                &path,
                [archive, size, self.task + 34],
                b.read,
            )?;
            scene.phase = 1;
        }
        match scene.phase {
            1 => {
                if scene.loaded != 0 {
                    self.setup_track(lang)?;
                    scene.phase = 2;
                }
                self.close_mesh(b.mesh)?;
                return Ok(u32::from(scene.loaded != 0));
            }
            2 | 4 => {
                let i = u32::from(scene.phase == 4);
                if self.host.request(
                    self.ram,
                    op::OpenArea,
                    [b.mesh + b.stride * i, b.device, b.paths[i as usize], b.root],
                )? != 0
                {
                    scene.phase += 1;
                }
            }
            3 | 5 => {
                let i = u32::from(scene.phase == 5);
                self.host.request(
                    self.ram,
                    op::InitStageDraw,
                    [self.task + 96 + i * NODE, b.mesh + b.stride * i, 0, 0],
                )?;
                if i == 0 {
                    self.close_mesh(b.mesh + b.stride)?;
                }
                scene.phase += 1;
            }
            6 if self
                .host
                .load_group(self.ram, "gameover_tetu_E.con", false)? =>
            {
                scene.phase += 1
            }
            7 => self.reveal(scene, 15)?,
            _ => {}
        }
        Ok(0)
    }

    pub(super) fn feather_light(&mut self) -> Result<()> {
        let mut track: Track = self.ram.read(self.task + 72)?;
        if track.remaining != 0 {
            self.look(self.ram.read(track.eyes)?, self.ram.read(track.targets)?)?;
            track.eyes += 16;
            track.targets += 16;
            track.remaining -= 1;
        }
        let strength = track.light as f32 / 600. * 1.32 + 0.68;
        track.light = (track.light + 1).min(600);
        self.ram.write(self.task + 72, bytes_of(&track))?;
        self.host.request(
            self.ram,
            op::Flare,
            [
                self.frame.effects,
                0x80000001,
                strength.to_bits(),
                self.task + 56,
            ],
        )?;
        Ok(())
    }
}
