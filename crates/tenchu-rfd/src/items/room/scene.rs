use super::*;
use crate::{
    campaign::process::bits,
    files,
    graphics::{
        overlay::{FROM_BLACK, TO_BLACK},
        packet::Sprite,
    },
    host::{Host, Memory, op},
    items::read_bag,
    model::appearance,
    tasks::{Spec, Tasks},
};
use bytemuck::{Pod, Zeroable, bytes_of};
use tenchu_assets::{ReadAt, Result};

const ARCHIVE: &str = "select_item_E.con";
const LOADING: u32 = 0x1000000;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Input {
    keys: Keys,
    hero: u32,
    language: u32,
    region: u32,
    flags: u32,
    stage: u32,
    bag: u32,
    owned: u32,
    extra: u32,
    saved: u32,
    backup: u32,
    camera: u32,
    mesh: u32,
    stride: u32,
    models: u32,
    tree: u32,
    room: u32,
    files: u32,
    device: u32,
    root: u32,
    path: u32,
    cloth: u32,
    file_read: u32,
    frame: u32,
    animation: u32,
    world: u32,
    view: u32,
    projection: u32,
}

#[derive(Default, PartialEq)]
enum Phase {
    #[default]
    Open,
    Read,
    Models,
    Labels,
    Enter,
    Choose,
    Fade,
    Close,
}

#[derive(Default)]
pub(crate) struct Scene {
    pub(super) room: Room,
    pub(super) labels: [Sprite; 5],
    pub(super) angle: f32,
    pub(super) hero: Hero,
    phase: Phase,
    choice: u32,
    stage: i16,
    archive: u32,
    geometry: u32,
    textures: u32,
    entrance: u32,
    exit: u32,
    frames: u32,
    eye: u32,
    target: u32,
    aiming: bool,
}

impl Input {
    fn item(&self, i: usize) -> u32 {
        self.models + i as u32 * appearance::STRIDE
    }

    fn load(
        &self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        model: u32,
        file: u32,
        mode: u32,
    ) -> Result<()> {
        if file >= 536 {
            return Err("Invalid RFD item room mesh".into());
        }
        let path = ram.read(self.files + file * 4)?;
        host.request(ram, op::InitFileProp, [model, self.device, path, mode])?;
        Ok(())
    }

    fn draw(&self, host: &mut Host<impl ReadAt>, ram: &mut Memory<'_>, model: u32) -> Result<()> {
        host.request(ram, op::AdvanceModel, [model, self.animation, 0, 0])?;
        host.request(ram, op::DrawModel, [self.world, model, 2, 0])?;
        Ok(())
    }
}

impl Scene {
    fn models(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
    ) -> Result<()> {
        let art = &host.files.hud.shop;
        let language = if s.region == 6 {
            6
        } else {
            s.language as usize
        };
        let [geometry, textures, entrance, exit] = art.entries[language];
        let tree = *art
            .trees
            .get(self.stage as usize)
            .ok_or("Invalid RFD item room stage")?;
        self.geometry = files::unpack(ram, &mut host.pool, self.archive, geometry)?;
        self.textures = files::unpack(ram, &mut host.pool, self.archive, textures)?;
        let hero = self.hero as usize;
        for (i, cell) in MENU[hero].iter().enumerate() {
            if cell.id < 0 {
                continue;
            }
            let file = host.files.hud.shop.meshes[cell.id as usize];
            let model = s.item(i);
            s.load(host, ram, model, file, 0)?;
            appearance::display_item(
                ram,
                model,
                host.files.hud.shop.positions[hero][i],
                cell.id == 23,
            )?;
            host.request(ram, op::BaseMotion, [model, s.animation, 0, 0])?;
        }
        s.load(host, ram, s.tree, tree, 1)?;
        host.request(ram, op::InitStageDraw, [s.room, s.mesh, 0, 0])?;
        self.entrance = files::unpack(ram, &mut host.pool, self.archive, entrance)?;
        self.exit = files::unpack(ram, &mut host.pool, self.archive, exit)?;
        host.pool.release(self.archive);
        ram.write(s.camera + 80, bytes_of(&800f32))?;
        let mut bag = read_bag(ram, s.bag)?;
        let mut stock = ram.read(s.owned)?;
        let mut saved = ram.read(s.saved)?;
        self.room.open(self.hero, &mut bag, &mut stock, &mut saved);
        ram.write(s.bag, bytes_of(&bag))?;
        ram.write(s.owned, bytes_of(&stock))?;
        ram.write(s.saved, bytes_of(&saved))?;
        host.request(ram, op::SetupLoadout, [s.bag, s.extra, 1, 31])?;
        Ok(())
    }

    fn load(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
        task: u32,
    ) -> Result<u32> {
        host.request(ram, op::ScreenQuad, [s.frame, 0xffffff, 0xff000000, 0])?;
        if self.phase == Phase::Open {
            self.hero = *Hero::ALL
                .get(s.hero as usize)
                .ok_or("Invalid RFD item room hero")?;
            host.graphics.overlay.fade.finish(TO_BLACK);
            self.stage = ram.read(s.stage)?;
            ram.write(s.stage, bytes_of(&31i16))?;
            host.request(ram, op::ResetLights, [0; 4])?;
            host.request(ram, op::LoadLighting, [33, 0, 0, 0])?;
            bits(ram, s.flags, 0, LOADING)?;
            let (path, size) = host
                .files
                .hud
                .shop
                .archives
                .get(s.language as usize)
                .ok_or("Unknown RFD item room language")?
                .clone();
            self.archive = host.pool.buffer(ram, size)?;
            host.files.start_read(
                ram,
                &mut host.pool,
                &mut host.tasks,
                &path,
                [self.archive, size, task + 0x65],
                s.file_read,
            )?;
            ram.write(s.mesh + 12, b"stg_model\\itemselect\\\0")?;
            host.request(ram, op::CloseArea, [s.mesh, 0, 0, 0])?;
            self.phase = Phase::Read;
        }
        match self.phase {
            Phase::Read => {
                if ram.read::<u8>(task + 0x65)? != 0
                    && host.request(ram, op::OpenArea, [s.mesh, s.device, s.path, s.root])? != 0
                {
                    self.phase = Phase::Models;
                }
            }
            Phase::Models => {
                self.models(host, ram, s)?;
                self.phase = Phase::Labels;
                return Ok(1);
            }
            Phase::Labels => {
                host.load_group(ram, ARCHIVE, true)?;
                let art = &host.files.hud.shop;
                self.labels = std::array::from_fn(|i| Sprite::from_layout(&art.labels[i]));
                if self.hero == Hero::Tesshu {
                    self.labels[1] = Sprite::from_layout(&art.labels[7]);
                    if s.region == 0 {
                        self.labels[0] = Sprite::from_layout(&art.labels[8]);
                    }
                }
                bits(ram, s.flags, 0x1800000, 0)?;
                host.request(ram, op::PlaySong, [0; 4])?;
                self.phase = Phase::Enter;
            }
            _ => unreachable!(),
        }
        Ok(0)
    }

    fn enter(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
    ) -> Result<()> {
        if self.frames == 0 {
            self.frames = ram.read(self.entrance)?;
            if self.frames == 0 || self.frames > 65535 {
                return Err("Invalid RFD item room camera".into());
            }
            self.eye = self.entrance + 16;
            self.target = self.eye + self.frames * 16;
            host.graphics.overlay.fade.start(20, FROM_BLACK);
        }
        for (address, path) in [(s.camera, &mut self.eye), (s.camera + 64, &mut self.target)] {
            let point = ram.read::<[f32; 4]>(*path)?;
            ram.write(address, bytes_of(&point))?;
            *path += 16;
        }
        self.frames -= 1;
        if self.frames == 0 {
            self.phase = Phase::Choose;
        }
        Ok(())
    }

    fn choose(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &mut Input,
        stock: &mut Inventory,
        bag: &mut Bag,
    ) -> Result<()> {
        if !self.aiming {
            ram.write(
                s.camera,
                bytes_of(&[1.40545f32, -307.161_2, -510.241_8, 1.]),
            )?;
            ram.write(
                s.camera + 64,
                bytes_of(&[-4.911_31f32, -89.272_67, 218.89528, 1.]),
            )?;
            self.aiming = true;
        }
        if s.keys.codes & EXTENDED != 0 && self.hero != Hero::Tesshu {
            self.labels[1].bounds(999 + 1728, 999 + 1936, 0, 0);
        }
        let effects = self.room.update(self.hero, &mut s.keys, bag, stock);
        for _ in 0..effects.moves {
            host.audio.stereo(22, Some(1), false, [0x3fff; 2]);
        }
        for (id, channel) in [
            (effects.purchase, 2),
            (effects.refund, 2),
            (effects.leave, 3),
        ] {
            if id != 0 {
                host.audio
                    .stereo(id.into(), Some(channel), false, [0x3fff; 2]);
            }
        }
        if effects.leave != 0 {
            self.phase = Phase::Fade;
        }
        let target = host.files.hud.shop.targets[self.room.cursor as usize];
        let x = ram.read::<f32>(s.camera + 64)?;
        let next = if (x - target).abs() > 1.1 {
            x + if target > x { 2. } else { -2. }
        } else {
            target
        };
        ram.write(s.camera + 64, bytes_of(&next))?;
        ram.write(s.bag, bytes_of(bag))?;
        Ok(())
    }

    fn draw(
        &self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        s: &Input,
        stock: &Inventory,
        choosing: bool,
    ) -> Result<()> {
        host.request(ram, op::LoadLighting, [33, 0, 0, 0])?;
        for i in 0..8 {
            ram.write(s.mesh + i * s.stride + 8, &[0; 4])?;
        }
        host.request(ram, op::SubmitModelNode, [s.world, s.room, 0, 0])?;
        s.draw(host, ram, s.tree)?;
        // Empty cells test the last word of the second saved loadout.
        let spare: Stock = ram.read(s.owned - 4)?;
        for (i, cell) in MENU[self.hero as usize].iter().enumerate() {
            let item = stock.entries.get(cell.id as usize).unwrap_or(&spare);
            if item.flags & UNLOCKED == 0 {
                continue;
            }
            let model = s.item(i);
            if choosing {
                appearance::highlight(ram, model, i == self.room.cursor as usize)?;
            }
            s.draw(host, ram, model)?;
        }
        Ok(())
    }

    fn close(&self, host: &mut Host<impl ReadAt>, ram: &mut Memory<'_>, s: &Input) -> Result<()> {
        host.pool.release(self.exit);
        host.pool.release(self.entrance);
        host.request(ram, op::CloseArea, [s.mesh, 0, 0, 0])?;
        host.request(ram, op::DropAppearance, [s.tree, s.cloth, 0, 0])?;
        for (i, cell) in MENU[self.hero as usize].iter().enumerate() {
            if cell.id >= 0 {
                host.request(ram, op::DropAppearance, [s.item(i), s.cloth, 0, 0])?;
            }
        }
        host.pool.release(self.textures);
        host.pool.release(self.geometry);
        if self.hero == Hero::Tesshu {
            let mut saved: save::Stock = ram.read(s.saved)?;
            saved.funds = self.room.funds;
            ram.write(s.saved, bytes_of(&saved))?;
        }
        ram.write(s.stage, bytes_of(&self.stage))?;
        host.release_group(ram, ARCHIVE)?;
        let bag = read_bag(ram, s.bag)?;
        ram.write(s.backup, bytes_of(&bag))?;
        ram.write(self.choice, bytes_of(&1u32))?;
        Ok(())
    }

    fn step(
        &mut self,
        host: &mut Host<impl ReadAt>,
        ram: &mut Memory<'_>,
        task: u32,
        address: u32,
    ) -> Result<u32> {
        let mut s: Input = ram.read(address)?;
        match self.phase {
            Phase::Fade => {
                // Start enters the last fade step directly, skipping the exit track.
                bits(ram, s.flags, 0, LOADING)?;
                host.graphics.overlay.fade.finish(TO_BLACK);
                self.phase = Phase::Close;
            }
            Phase::Close => {
                self.close(host, ram, &s)?;
                return Ok(2);
            }
            Phase::Enter | Phase::Choose => {
                let choosing = self.phase == Phase::Choose;
                let mut stock: Inventory = ram.read(s.owned)?;
                let mut bag = read_bag(ram, s.bag)?;
                if choosing {
                    self.choose(host, ram, &mut s, &mut stock, &mut bag)?;
                } else {
                    Room::enable(self.hero, &mut s.keys, &mut stock);
                    self.enter(host, ram, &s)?;
                }
                ram.write(address, bytes_of(&s.keys))?;
                ram.write(s.owned, bytes_of(&stock))?;
                self.draw(host, ram, &s, &stock, choosing)?;
                if choosing {
                    let camera = [ram.read(s.view)?, ram.read(s.projection)?];
                    self.overlay(
                        &mut host.graphics.queue,
                        &host.files.hud.shop,
                        &stock,
                        &bag,
                        camera,
                    )?;
                }
            }
            _ => return self.load(host, ram, &s, task),
        }
        Ok(0)
    }
}

pub(crate) fn request(
    host: &mut Host<impl ReadAt>,
    ram: &mut Memory<'_>,
    service: u32,
    [a, b, c, _]: [u32; 4],
) -> Result<u32> {
    match service {
        op::StartItemRoom => {
            let task = host.tasks.schedule(
                ram,
                &mut host.pool,
                Spec {
                    callback: a,
                    alternate: 0,
                    group: 2,
                    size: c,
                    priority: 16,
                    label: *b"SlIt",
                },
            )?;
            host.shop = Some(Box::new(Scene {
                choice: b,
                ..Default::default()
            }));
            Ok(task)
        }
        op::StepItemRoom => {
            let mut scene = host.shop.take().ok_or("RFD item room is closed")?;
            let action = scene.step(host, ram, a, b)?;
            if action == 2 {
                Tasks::destroy(ram, a)?;
            } else {
                host.shop = Some(scene);
            }
            Ok(action)
        }
        _ => {
            display::funds(&mut host.graphics.queue, ram.read(a)?)?;
            Ok(0)
        }
    }
}
