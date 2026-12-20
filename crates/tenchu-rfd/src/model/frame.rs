//! The queue is traversed once, switching the device between views per
//! node. The logical model view can differ from the device viewport.
use super::appearance::draw;
use super::*;
use crate::{
    effects::screen::ColorVertex,
    graphics::{Command, Device, EffectPass, Graphics, Layer},
    host::{Host, op},
    sky,
};
use std::mem::offset_of;

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Port {
    camera: u32,
    view: u32,
    projection: u32,
    ortho: u32,
    words: u32,
    offsets: u32,
    count: i32,
}

fn viewport(device: &mut Device, view: Option<usize>) {
    device.viewport = match view {
        Some(0) => [0, 0, 320, 480],
        Some(_) => [320, 0, 320, 480],
        None => [0, 0, 640, 480],
    };
    device.depth = [0., 1.];
}

impl Port {
    fn set(
        self,
        ram: &mut Memory<'_>,
        device: u32,
        view: Option<usize>,
        resize: bool,
    ) -> Result<()> {
        let transforms: [Matrix; 2] = [ram.read(self.view)?, ram.read(self.projection)?];
        ram.write(
            device + offset_of!(Device, transforms) as u32,
            bytes_of(&transforms),
        )?;
        if resize {
            let mut state: Device = ram.read(device)?;
            viewport(&mut state, view);
            ram.write(device, bytes_of(&state))?;
        }
        Ok(())
    }

    fn main(self, ram: &Memory<'_>) -> Result<[f32; 4]> {
        if self.camera == 0 {
            Ok([0.; 4])
        } else {
            ram.read(self.camera)
        }
    }
}

#[derive(Clone, Copy, Pod, Zeroable)]
#[repr(C)]
struct Frame {
    list: draw_list::List,
    actor: draw::Scene,
    props: legacy::Scene,
    ports: [Port; 2],
    device: u32,
    display: u32,
    mask: u32,
    connected: u32,
    online: u32,
    suspended: u32,
    moon: u32,
    layout: u32,
    screen: u32,
    cameras: u32,
    cloth: u32,
    count: u32,
    preceding: u32,
    buffer: u32,
    previous: u32,
    players: [[u32; 2]; 2],
    active: u32,
    effect: u32,
    camera: u32,
}

fn shade(graphics: &mut Graphics, ram: &mut Memory<'_>, device: u32) -> Result<()> {
    let mut state: Device = ram.read(device)?;
    viewport(&mut state, None);
    state.stage[0][16] = 4;
    state.stage[0][12] = 4;
    state.render[59] = 1;
    state.render[62] = 0x302;
    state.render[63] = 0x303;
    state.render[144] = 1;
    state.render[70] = 0x201;
    state.render[143] = 0;
    state.render[147] = 0;
    state.textures[0] = 0;
    state.shader = 0x44;
    let strip = [[0., 0.], [0., 480.], [640., 0.], [640., 480.]].map(|[x, y]| ColorVertex {
        position: [x, y, 0., 1.],
        color: 0x70040404,
    });
    graphics.frame.inline(&state, 6, &strip, Layer::World);
    state.render[143] = 1;
    state.render[144] = 0;
    graphics.frame.commands.push(Command::Clear {
        target: state.target,
        flags: 2,
        color: 0,
        depth: 1.,
    });
    ram.write(device, bytes_of(&state))
}

impl Frame {
    fn split(&self) -> bool {
        self.connected == 0 && self.actor.flags & draw::SPLIT != 0
    }
    fn single(&self) -> bool {
        self.connected == 0 && !self.split()
    }
    fn indices(&self) -> std::ops::RangeInclusive<usize> {
        let first = usize::from(self.connected != 0 && self.actor.host == 0);
        first..=if self.split() { 1 } else { first }
    }
    fn select(&mut self, index: usize) {
        self.camera = self.ports[index].camera;
        self.active = index as u32;
        self.actor.view = index as u32;
    }
    fn area<S>(&self, host: &mut Host<S>, ram: &mut Memory<'_>, mesh: u32) -> Result<()> {
        let scene = stage::Scene {
            stage: self.actor.stage,
            mode: self.actor.draw.mode,
            flags: self.actor.flags,
            screen: self.screen,
        };
        host.submission
            .deferred
            .render(&mut host.graphics, ram, self.device, mesh, scene)
    }
    fn sky<S>(&mut self, host: &mut Host<S>, ram: &mut Memory<'_>, index: usize) -> Result<()> {
        let port = self.ports[index];
        port.set(ram, self.device, self.split().then_some(index), true)?;
        if self.actor.draw.demo & 1 != 0 {
            return Ok(());
        }
        let slot = if self.single() { 0 } else { index as u32 + 1 };
        let settings = self.cameras + 164 * slot;
        let sky = sky::View {
            primary: self.ports[0].main(ram)?,
            eye: port.main(ram)?,
            target: if port.camera != 0 {
                ram.read(port.camera + 64)?
            } else {
                [0.; 4]
            },
            center: ram.read(settings + 12)?,
            near: ram.read(settings + 28)?,
            far: ram.read(settings + 32)?,
            stage: self.actor.stage,
            layout: self.layout,
            viewport: slot,
            connected: self.connected,
            suspended: self.suspended,
            moon: self.moon,
        };
        let mut state: Device = ram.read(self.device)?;
        if host.sky.draw(
            &host.files.skies,
            sky,
            &mut state,
            &mut host.graphics.frame,
            &host.graphics.queue,
        ) {
            self.effect = index as u32;
        }
        ram.write(self.device, bytes_of(&state))
    }

    fn models<S>(&mut self, host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
        let phase = &mut host.submission.highlight;
        if self.actor.flags & draw::PAUSED == 0 {
            *phase += 4;
            if *phase > 280 {
                *phase = -20;
            }
        }
        let level = *phase;
        for i in self.indices() {
            self.sky(host, ram, i)?;
        }
        let mut shaded = false;
        let mut doors = [false; 2];
        let mut address = self.list.head;
        while address != u32::MAX {
            let node: draw_list::Node = ram.read(address)?;
            let kind = node.kind & 255;
            match kind {
                1 | 11 | 13 => {
                    if kind == 1 && self.online == 0 {
                        self.props.highlight = i32::from(ram.read::<i32>(address + 0x38)? != 0);
                        if self.props.highlight != 0 {
                            self.props.level = level;
                        }
                    }
                    if kind == 13 && !shaded {
                        shade(&mut host.graphics, ram, self.device)?;
                        shaded = true;
                    }
                    let flags = if kind == 13 {
                        ram.read::<u32>(address + 0x4c)?
                    } else {
                        0
                    };
                    for i in self.indices() {
                        if kind == 11 && self.mask & 4 != 0 {
                            continue;
                        }
                        if self.single() {
                            self.camera = self.ports[0].camera;
                        } else {
                            self.ports[i].set(
                                ram,
                                self.device,
                                self.split().then_some(i),
                                self.split() || kind == 1 && i == 0,
                            )?;
                            if kind == 13 && flags & (0x100 << i) == 0 {
                                continue;
                            }
                            self.select(i);
                        }
                        match kind {
                            1 if !self.single() || self.mask & 1 == 0 => {
                                let context = [
                                    self.actor.resources,
                                    self.props.legacy,
                                    self.camera,
                                    self.actor.view,
                                    self.props.mode,
                                    self.previous,
                                    self.buffer,
                                ];
                                let mesh = draw::prop(host, ram, address, self.device, context)?;
                                if mesh != 0 {
                                    let owner = if (self.props.equipment
                                        ..self.props.equipment + 36 * legacy::STRIDE)
                                        .contains(&mesh)
                                        && (host.outfits.iter().any(|o| o.weapon != 0)
                                            || host.tools.tweaks.sheathing.enabled)
                                    {
                                        let parent = ram.read::<u32>(address + 68)?;
                                        self.players
                                            .iter()
                                            .position(|p| parent != 0 && p[0] == parent)
                                    } else {
                                        None
                                    };
                                    let stowed =
                                        owner.is_some_and(|i| host.tools.stances[i].hide_model());
                                    let weapon = owner
                                        .filter(|_| !stowed)
                                        .map_or(0, |i| host.outfits[i].weapon);
                                    let first = host.graphics.frame.commands.len();
                                    legacy::prop(
                                        host,
                                        ram,
                                        self.device,
                                        mesh,
                                        &self.props,
                                        weapon,
                                    )?;
                                    if stowed {
                                        // Keep the light and device changes for subsequent draws.
                                        host.graphics.frame.commands.truncate(first);
                                    }
                                }
                            }
                            11 if self.actor.draw.demo & 1 == 0 => {
                                self.area(host, ram, ram.read(address + 0x1a514)?)?;
                                if !doors[i]
                                    && self.actor.fade != 128
                                    && (!self.single() || self.mask & 1 == 0)
                                {
                                    legacy::doors(host, ram, self.device, self.props)?;
                                    doors[i] = true;
                                }
                                cloth::stage::frame(
                                    host,
                                    ram,
                                    self.cloth,
                                    self.count,
                                    [
                                        self.device,
                                        self.props.legacy,
                                        self.preceding,
                                        self.props.mode,
                                        self.actor.wind,
                                        self.actor.weapon,
                                    ],
                                    true,
                                )?;
                            }
                            13 if !self.single() || self.mask & 8 == 0 => {
                                let player = self.players.iter().position(|p| p[0] == address);
                                self.actor.player = player.map_or(0, |i| self.players[i][1]);
                                draw::actor(
                                    host,
                                    ram,
                                    address,
                                    self.device,
                                    u32::from(node.mode & 3),
                                    &self.actor,
                                    player,
                                )?;
                            }
                            _ => {}
                        }
                        if kind != 11 && self.single() && self.display & 0x10000 != 0 {
                            draw::axes(host, ram, address, self.device, self.actor.draw.scratch)?;
                        }
                    }
                }
                2 | 14 => {
                    if self.single() {
                        self.camera = self.ports[0].camera;
                    } else {
                        let flags = if kind == 2 {
                            ram.read::<u32>(address + 0x4c)?
                        } else {
                            0x300
                        };
                        if flags & 0x100 != 0 {
                            self.select(0)
                        }
                        if flags & 0x200 != 0 {
                            self.select(1)
                        }
                    }
                }
                3 if !self.single() => {
                    let flags = ram.read::<u32>(address + 0x108)?;
                    if flags & 0x100 != 0 {
                        self.actor.view = 0
                    }
                    if flags & 0x200 != 0 {
                        self.actor.view = 1
                    }
                }
                _ => {}
            }
            ram.write(address + 4, bytes_of(&kind))?;
            address = node.previous;
        }
        self.list.reset(ram)?;
        if self.connected != 0 {
            let i = usize::from(self.actor.host == 0);
            self.ports[i].set(ram, self.device, None, true)?;
        }
        Ok(())
    }

    fn effects<S>(&self, host: &mut Host<S>, ram: &mut Memory<'_>) -> Result<()> {
        for i in self.indices() {
            let port = self.ports[i];
            if self.split() {
                port.set(ram, self.device, Some(i), true)?;
            }
            // Both views share the queue. The first pass drains it.
            self.area(host, ram, 0)?;
            if port.count > 0 {
                host.graphics.draw_effects(
                    ram,
                    EffectPass {
                        device: self.device,
                        words: port.words,
                        offsets: port.offsets,
                        count: port.count as u32,
                        capture: self.actor.capture[0],
                        projection: port.projection,
                        ortho: port.ortho,
                    },
                )?;
            }
        }
        if self.split() {
            let mut state: Device = ram.read(self.device)?;
            viewport(&mut state, None);
            ram.write(self.device, bytes_of(&state))?;
        }
        Ok(())
    }
}

pub(crate) fn request<S>(
    host: &mut Host<S>,
    ram: &mut Memory<'_>,
    service: u32,
    [address, port, index, _]: [u32; 4],
) -> Result<u32> {
    if service == op::ModelViewport {
        let port: Port = ram.read(port)?;
        port.set(
            ram,
            address,
            (index != u32::MAX).then_some(index as usize),
            true,
        )?;
    } else {
        let mut frame: Frame = ram.read(address)?;
        if service == op::ModelFrame {
            frame.models(host, ram)?;
            ram.write(address, bytes_of(&frame))?;
        } else {
            frame.effects(host, ram)?;
            host.cues.frame.clear(ram)?;
        }
    }
    Ok(0)
}
