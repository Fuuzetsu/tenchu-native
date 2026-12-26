// A slot maps a PS1 page or CLUT to a fixed address in GS memory.
// Eviction must not move any of the surviving slots.
use tenchu_core::effects::TextureMove;

#[derive(Default)]
pub struct Slots<const LIMIT: usize, K = u16> {
    entries: Vec<Option<K>>,
    next: usize,
}

impl<const LIMIT: usize, K: Copy + Eq> Slots<LIMIT, K> {
    pub fn clear(&mut self) {
        self.entries.clear();
        self.next = 0;
    }

    pub fn lookup(&mut self, key: K) -> (u32, bool) {
        if let Some(slot) = self.entries.iter().position(|&entry| entry == Some(key)) {
            return (slot as u32, true);
        }
        let slot = if let Some(empty) = self.entries.iter().position(Option::is_none) {
            empty
        } else if self.entries.len() < LIMIT {
            self.entries.push(None);
            self.entries.len() - 1
        } else {
            let slot = self.next;
            self.next = (slot + 1) % LIMIT;
            slot
        };
        self.entries[slot] = Some(key);
        (slot as u32, false)
    }

    pub fn discard(&mut self, dirty: impl Fn(K) -> bool) {
        for slot in &mut self.entries {
            if slot.is_some_and(&dirty) {
                *slot = None;
            }
        }
    }
}

fn overlaps(m: &TextureMove, x: u16, y: u16, w: u16, h: u16) -> bool {
    let [dx, dy] = m.destination;
    let [_, _, width, height] = m.source;
    let end = x + w;
    // PS1 page reads and palette lookups wrap at the end of the VRAM row.
    dy < y + h && dy + height > y && ((dx < end && dx + width > x) || end > 1024 && dx < end - 1024)
}

pub fn page(m: &TextureMove, key: u16) -> bool {
    let width = match key >> 7 {
        0 => 64,
        1 => 128,
        _ => 256,
    };
    overlaps(m, (key & 15) * 64, (key & 16) * 16, width, 256)
}

pub fn palette(m: &TextureMove, key: u16) -> bool {
    overlaps(m, (key & 63) * 16, (key >> 6) & 511, 256, 1)
}

#[test]
fn wraparound_scroll_keeps_other_slots_and_palettes_resident() {
    let movement = TextureMove {
        source: [0, 0, 2, 1],
        destination: [5, 256],
    };
    let mut pages = Slots::<3>::default();
    let wrapped = 31 | 128;
    let top = 15 | 128;
    for key in [top, wrapped, 31] {
        assert!(!pages.lookup(key).1);
    }
    pages.discard(|p| page(&movement, p));
    assert_eq!(pages.lookup(31), (2, true));
    assert_eq!(pages.lookup(top), (0, true));
    assert_eq!(pages.lookup(wrapped), (1, false));
    assert!(palette(&movement, (256 << 6) | 63));
    assert!(!palette(&movement, (255 << 6) | 63));
    assert!(!palette(&movement, (256 << 6) | 1));
    assert_eq!(pages.lookup(20), (0, false));
    assert_eq!(pages.lookup(wrapped), (1, true));
    pages.clear();
    assert_eq!(pages.lookup(wrapped), (0, false));
}
