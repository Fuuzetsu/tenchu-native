use tenchu_assets::texture::Vram;

// GIF DMA tags discard the bottom four address bits. A Vec<u16> can
// start halfway through a quadword with the EE's 32-bit allocator.
#[repr(C, align(64))]
pub struct Page([u16; 256 * 256]);

impl Default for Page {
    fn default() -> Self {
        Self([0; 256 * 256])
    }
}

impl Page {
    pub fn load(&mut self, page: u16, vram: &Vram) -> &[u16] {
        let mode = (page >> 7) & 3;
        let x = usize::from(page & 15) * 64;
        let y = usize::from(page & 16) * 16;
        let pitch = if mode >= 2 { 256 } else { 128 };
        let data = &mut self.0[..256 * pitch];
        for (v, row) in data.chunks_exact_mut(pitch).enumerate() {
            let src = &vram.words[(v + y) * 1024..][..1024];
            if mode == 0 {
                for (&word, dst) in src[x..x + 64].iter().zip(row.chunks_exact_mut(2)) {
                    dst[0] = (word & 15) | ((word & 240) << 4);
                    dst[1] = ((word >> 8) & 15) | ((word >> 4) & 0xf00);
                }
            } else {
                let count = pitch.min(1024 - x);
                row[..count].copy_from_slice(&src[x..x + count]);
                row[count..].copy_from_slice(&src[..pitch - count]);
            }
        }
        data
    }
}

#[test]
fn dma_pages_match_ps1_texels_including_right_edge_wrap() {
    let mut vram = Vram::default();
    for (i, word) in vram.words.iter_mut().enumerate() {
        *word = (i as u16).wrapping_mul(35173) ^ (i >> 10) as u16;
    }
    let mut staging = Box::<Page>::default();
    for page in [31, 31 | 128, 31 | 256] {
        let words = staging.load(page, &vram);
        assert!(words.as_ptr().cast::<u128>().is_aligned());
        for i in 0..256 * 256 {
            let expected = vram.texel(page, 0, [(i % 256) as u16, (i / 256) as u16]);
            let actual = if page >= 256 {
                words[i]
            } else {
                let index = words[i / 2].to_le_bytes()[i % 2];
                vram.words[usize::from(index)]
            };
            assert_eq!(actual, expected);
        }
    }
}
