//! Two local consoles share an in-process ad hoc group. The retail lobby,
//! command stream and input datagrams keep their original packet formats.
//! Matching callbacks run between updates on the same thread as the tasks.
#![allow(non_snake_case, clippy::too_many_arguments)]
use crate::{Game, data, retail::field};
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, VecDeque},
    rc::Rc,
};
use tenchu_assets::Result;

const WOULD_BLOCK: i32 = 0x80410709u32 as i32;
const ADDRESSES: [[u8; 6]; 2] = [[2, 0, 0, 0, 0, 1], [2, 0, 0, 0, 0, 2]];
const PLAYING: i32 = 0x20000027;

#[derive(Default)]
struct Endpoint {
    connected: bool,
    matching: bool,
    hello: Vec<u8>,
    events: VecDeque<i32>,
    listeners: BTreeMap<u16, u16>,
    sockets: BTreeMap<u16, u16>,
    stream: BTreeMap<u16, VecDeque<u8>>,
    packets: VecDeque<(u16, u16, Vec<u8>)>,
}
#[derive(Default)]
pub(crate) struct Link {
    side: usize,
    group: Rc<RefCell<[Endpoint; 2]>>,
    network: Cell<i32>,
    message: Cell<i32>,
    waiting: Cell<u16>,
}

impl Game {
    pub fn link_local(a: &mut Game, b: &mut Game) {
        let group = Rc::new(RefCell::new(Default::default()));
        for (side, g) in [a, b].into_iter().enumerate() {
            g.link = Link {
                side,
                group: group.clone(),
                ..Default::default()
            };
            g.sceNetGetLocalEtherAddr(data::lobby + field::NetworkLobby_address);
        }
    }
    pub fn quick_multiplayer(&mut self) -> Result<()> {
        self.ready_screen_manager()?;
        self.put_u32(data::missionRules, 4);
        let screen = self
            .task(data::updateScreenManager)
            .ok_or("Missing screen manager")?;
        self.put_i32(screen + field::ScreenManager_step, 1001);
        self.put_i32(screen + field::ScreenManager_next, 11);
        Ok(())
    }
    pub(crate) fn init_link(&self) {
        self.resetNetworkDialogs();
        self.put_i32(data::lobby + field::NetworkLobby_step, -1);
        self.put_i32(data::lobby + field::NetworkLobby_handler, 1);
        self.setNetworkRole(1);
        self.clearNetworkEvents();
    }
    fn matching_event(&self, event: i32, hello: &[u8]) {
        let temp = self.locals(16 + hello.len() as i32);
        self.write_address(temp.at(0), 1 - self.link.side);
        let p = temp.at(16) as usize;
        self.memory.borrow_mut()[p..p + hello.len()].copy_from_slice(hello);
        self.onMatchingEvent(1, event, temp.at(0), hello.len() as i32, temp.at(16));
    }
    pub(crate) fn pump_link(&self) {
        let side = self.link.side;
        let (events, listing) = {
            let mut link = self.link.group.borrow_mut();
            let events = std::mem::take(&mut link[side].events);
            let listing = if link[side].matching
                && link[1 - side].matching
                && self.isNetworkHost() == 0
                && self.getNetworkState() == 4
            {
                link[1 - side].hello.clone()
            } else {
                Vec::new()
            };
            (events, listing)
        };
        if !listing.is_empty() {
            self.matching_event(1, &listing)
        }
        for event in events {
            self.matching_event(event, &[])
        }
    }
    pub(crate) fn wait_for_peer(&self) -> bool {
        if self.getNetworkState() != PLAYING || self.link.waiting.get() == 0 {
            return false;
        }
        self.updatePeerRequests();
        if self.networkInputReady() != 0 {
            self.link.waiting.set(0);
            return false;
        }
        let frames = self.link.waiting.get() + 1;
        if frames >= 600 {
            self.setNetworkInterrupt(1);
            self.link.waiting.set(0);
            return false;
        }
        self.link.waiting.set(frames);
        true
    }
    pub(crate) fn defer_peer(&self) {
        self.link.waiting.set(1);
    }
    fn write_address(&self, p: i32, index: usize) {
        for (i, b) in ADDRESSES[index].into_iter().enumerate() {
            self.put_u8(p + i as i32, b);
        }
    }
    pub(crate) fn sceNetGetLocalEtherAddr(&self, p: i32) -> i32 {
        self.write_address(p, self.link.side);
        0
    }
    pub(crate) fn sceNetEtherNtostr(&self, p: i32, out: i32) {
        let mac = (0..6)
            .map(|i| format!("{:02x}", self.u8(p + i)))
            .collect::<Vec<_>>()
            .join(":");
        for (i, b) in mac.bytes().chain([0]).enumerate() {
            self.put_u8(out + i as i32, b);
        }
    }
    pub(crate) fn sceNetAdhocctlGetState(&self, p: i32) -> i32 {
        self.put_i32(
            p,
            i32::from(self.link.group.borrow()[self.link.side].connected),
        );
        0
    }
    pub(crate) fn sceNetAdhocctlScan(&self) -> i32 {
        self.onNetworkEvent(3, 0, 0);
        0
    }
    pub(crate) fn sceNetAdhocctlGetPeerList(&self, size: i32, p: i32) -> i32 {
        let other = self.link.group.borrow()[1 - self.link.side].connected;
        self.put_i32(size, if other { 0x8c } else { 0 });
        if other {
            self.put_i32(p, 0);
        }
        0
    }
    pub(crate) fn sceNetAdhocctlDisconnect(&self) -> i32 {
        let mut link = self.link.group.borrow_mut();
        let side = self.link.side;
        if link[side].connected && link[1 - side].matching {
            link[1 - side].events.push_back(10);
        }
        link[side] = Endpoint::default();
        self.onNetworkEvent(2, 0, 0);
        0
    }
    pub(crate) fn sceNetAdhocMatchingStart(
        &self,
        id: i32,
        _ep: i32,
        _es: i32,
        _ip: i32,
        _is: i32,
        n: i32,
        buf: i32,
    ) -> i32 {
        self.link.group.borrow_mut()[self.link.side].matching = true;
        self.sceNetAdhocMatchingSetHelloOpt(id, n, buf)
    }
    pub(crate) fn sceNetAdhocMatchingSetHelloOpt(&self, _id: i32, n: i32, buf: i32) -> i32 {
        let mut link = self.link.group.borrow_mut();
        if !(0..=8192).contains(&n) {
            return -1;
        }
        link[self.link.side].hello =
            self.memory.borrow()[buf as usize..(buf + n) as usize].to_vec();
        0
    }
    pub(crate) fn sceNetAdhocMatchingSelectTarget(
        &self,
        _id: i32,
        _p: i32,
        _n: i32,
        _data: i32,
    ) -> i32 {
        let side = self.link.side;
        let mut link = self.link.group.borrow_mut();
        if !link[1 - side].matching {
            return -1;
        }
        if self.isNetworkHost() != 0 {
            link[1 - side].events.extend([6, 7]);
            link[side].events.push_back(7);
        } else {
            link[1 - side].events.push_back(2)
        }
        0
    }
    pub(crate) fn sceNetAdhocMatchingCancelTarget(&self, _id: i32, _p: i32) -> i32 {
        let event = if self.isNetworkHost() != 0 { 4 } else { 5 };
        self.link.group.borrow_mut()[1 - self.link.side]
            .events
            .push_back(event);
        0
    }
    pub(crate) fn sceNetAdhocMatchingStop(&self, _id: i32) -> i32 {
        let mut link = self.link.group.borrow_mut();
        link[self.link.side].matching = false;
        link[self.link.side].hello.clear();
        0
    }
    pub(crate) fn sceNetAdhocPtpListen(
        &self,
        _a: i32,
        port: u16,
        _b: i32,
        _d: i32,
        _c: i32,
        _q: i32,
        _f: i32,
    ) -> i32 {
        self.link.group.borrow_mut()[self.link.side]
            .listeners
            .insert(port, 0);
        i32::from(port) + 65536
    }
    pub(crate) fn sceNetAdhocPtpAccept(
        &self,
        id: i32,
        mac: i32,
        port: i32,
        _timeout: i32,
        _flags: i32,
    ) -> i32 {
        let mut link = self.link.group.borrow_mut();
        let me = &mut link[self.link.side];
        let local = id as u16;
        match me.listeners.get(&local).copied() {
            Some(remote) if remote != 0 => {
                me.sockets.insert(local, remote);
                self.write_address(mac, 1 - self.link.side);
                self.put_u16(port, remote);
                i32::from(local)
            }
            _ => WOULD_BLOCK,
        }
    }
    pub(crate) fn sceNetAdhocPtpOpen(
        &self,
        _a: i32,
        src: u16,
        _b: i32,
        dst: u16,
        _s: i32,
        _d: i32,
        _c: i32,
        _f: i32,
    ) -> i32 {
        self.link.group.borrow_mut()[self.link.side]
            .sockets
            .insert(src, dst);
        i32::from(src)
    }
    pub(crate) fn sceNetAdhocPtpConnect(&self, id: i32, _timeout: i32, _flags: i32) -> i32 {
        let mut link = self.link.group.borrow_mut();
        let side = self.link.side;
        let Some(&remote) = link[side].sockets.get(&(id as u16)) else {
            return -1;
        };
        if let Some(pair) = link[1 - side].listeners.get_mut(&remote) {
            *pair = id as u16;
            0
        } else {
            WOULD_BLOCK
        }
    }
    pub(crate) fn sceNetAdhocPtpSend(&self, id: i32, p: i32, size: i32, _t: i32, _f: i32) -> i32 {
        let side = self.link.side;
        let mut link = self.link.group.borrow_mut();
        let Some(&port) = link[side].sockets.get(&(id as u16)) else {
            return -1;
        };
        let bytes = self.u32(size) as usize;
        let queue = link[1 - side].stream.entry(port).or_default();
        if queue.len() + bytes > 1024 * 1024 {
            return WOULD_BLOCK;
        }
        queue.extend(&self.memory.borrow()[p as usize..p as usize + bytes]);
        0
    }
    pub(crate) fn sceNetAdhocPtpRecv(&self, id: i32, p: i32, size: i32, _t: i32, _f: i32) -> i32 {
        let mut link = self.link.group.borrow_mut();
        let queue = link[self.link.side].stream.entry(id as u16).or_default();
        if queue.is_empty() {
            return WOULD_BLOCK;
        }
        let n = queue.len().min(self.u32(size) as usize);
        self.memory.borrow_mut()[p as usize..p as usize + n]
            .copy_from_slice(&queue.make_contiguous()[..n]);
        queue.drain(..n);
        self.put_i32(size, n as i32);
        0
    }
    pub(crate) fn sceNetAdhocPtpClose(&self, id: i32, _f: i32) -> i32 {
        let mut link = self.link.group.borrow_mut();
        let me = &mut link[self.link.side];
        if id > 65535 {
            me.listeners.remove(&(id as u16));
        } else {
            me.sockets.remove(&(id as u16));
            me.stream.remove(&(id as u16));
        }
        0
    }
    pub(crate) fn sceNetAdhocPdpCreate(&self, _a: i32, port: u16, _size: i32, _flags: i32) -> i32 {
        i32::from(port)
    }
    pub(crate) fn sceNetAdhocPdpDelete(&self, id: i32, _flags: i32) -> i32 {
        self.link.group.borrow_mut()[self.link.side]
            .packets
            .retain(|(_, port, _)| i32::from(*port) != id);
        0
    }
    pub(crate) fn sceNetAdhocPdpSend(
        &self,
        id: i32,
        _mac: i32,
        port: u16,
        p: i32,
        n: u32,
        _t: i32,
        _f: i32,
    ) -> i32 {
        let mut link = self.link.group.borrow_mut();
        let packets = &mut link[1 - self.link.side].packets;
        if packets.len() >= 128 {
            return WOULD_BLOCK;
        }
        packets.push_back((
            id as u16,
            port,
            self.memory.borrow()[p as usize..p as usize + n as usize].to_vec(),
        ));
        0
    }
    pub(crate) fn sceNetAdhocPdpRecv(
        &self,
        id: i32,
        mac: i32,
        port: i32,
        p: i32,
        size: i32,
        _t: i32,
        _f: i32,
    ) -> i32 {
        let mut link = self.link.group.borrow_mut();
        let packets = &mut link[self.link.side].packets;
        let Some(i) = packets.iter().position(|(_, dst, _)| i32::from(*dst) == id) else {
            return WOULD_BLOCK;
        };
        let (src, _, bytes) = packets.remove(i).unwrap();
        self.write_address(mac, 1 - self.link.side);
        self.put_u16(port, src);
        let n = (self.u32(size) as usize).min(bytes.len());
        self.memory.borrow_mut()[p as usize..p as usize + n].copy_from_slice(&bytes[..n]);
        self.put_u32(size, n as u32);
        0
    }

    pub(crate) fn sceUtilityNetconfGetStatus(&self) -> i32 {
        self.link.network.get()
    }
    pub(crate) fn sceUtilityNetconfInitStart(&self, p: i32) -> i32 {
        self.put_i32(p + field::DialogHeader_result, 0);
        self.link.network.set(2);
        0
    }
    pub(crate) fn sceUtilityNetconfUpdate(&self, _speed: i32) -> i32 {
        self.link.group.borrow_mut()[self.link.side].connected = true;
        self.link.network.set(3);
        0
    }
    pub(crate) fn sceUtilityNetconfShutdownStart(&self) -> i32 {
        self.link.network.set(0);
        0
    }
    pub(crate) fn sceUtilityMsgDialogGetStatus(&self) -> i32 {
        self.link.message.get()
    }
    pub(crate) fn sceUtilityMsgDialogInitStart(&self, p: i32) -> i32 {
        self.put_i32(p + field::DialogHeader_result, 0);
        self.link.message.set(2);
        0
    }
    pub(crate) fn sceUtilityMsgDialogUpdate(&self, _speed: i32) -> i32 {
        self.link.message.set(3);
        0
    }
    pub(crate) fn sceUtilityMsgDialogShutdownStart(&self) -> i32 {
        self.link.message.set(0);
        0
    }
}
// There are no kernel threads or asynchronous callbacks on a local link.
impl Game {
    pub(crate) fn sceKernelCreateSema(
        &self,
        _a0: i32,
        _a1: i32,
        _a2: i32,
        _a3: i32,
        _a4: i32,
    ) -> i32 {
        1
    }
    pub(crate) fn sceKernelDeleteSema(&self, _a0: i32) -> i32 {
        0
    }
    pub(crate) fn sceKernelSignalSema(&self, _a0: i32, _a1: i32) -> i32 {
        0
    }
    pub(crate) fn sceKernelWaitSema(&self, _a0: i32, _a1: i32, _a2: i32) -> i32 {
        0
    }
    pub(crate) fn sceNetAdhocMatchingCreate(
        &self,
        _a0: i32,
        _a1: i32,
        _a2: u16,
        _a3: i32,
        _a4: i32,
        _a5: i32,
        _a6: i32,
        _a7: i32,
        _a8: i32,
    ) -> i32 {
        1
    }
    pub(crate) fn sceNetAdhocMatchingDelete(&self, _a0: i32) -> i32 {
        0
    }
    pub(crate) fn sceNetAdhocMatchingInit(&self, _a0: i32) -> i32 {
        0
    }
    pub(crate) fn sceNetAdhocMatchingTerm(&self) -> i32 {
        0
    }
    pub(crate) fn sceNetAdhocPtpFlush(&self, _a0: i32, _a1: i32, _a2: i32) -> i32 {
        0
    }
    pub(crate) fn sceNetAdhocTerm(&self) -> i32 {
        0
    }
    pub(crate) fn sceNetAdhocctlDelHandler(&self, _a0: i32) -> i32 {
        0
    }
    pub(crate) fn sceNetAdhocctlTerm(&self) -> i32 {
        0
    }
    pub(crate) fn sceNetTerm(&self) -> i32 {
        0
    }
}
