// AudioOut accepts multiples of 256 frames. Preserve the remainder of
// each 1,600-frame game tick until the next one.
#[derive(Default)]
pub struct Output {
    pending: Vec<[i16; 2]>,
}

impl Output {
    pub fn push(
        &mut self,
        mut frames: &[[i16; 2]],
        mut submit: impl FnMut(&[[i16; 2]]) -> bool,
    ) -> Result<(), String> {
        while !frames.is_empty() {
            let n = frames.len().min(256 - self.pending.len());
            self.pending.extend_from_slice(&frames[..n]);
            frames = &frames[n..];
            if self.pending.len() == 256 {
                if !submit(&self.pending) {
                    return Err("Audio output failed".into());
                }
                self.pending.clear();
            }
        }
        Ok(())
    }
}

#[test]
fn stereo_and_tick_boundaries_survive_output_buffering() {
    let input: Vec<_> = (0..6400).map(|x| [x, -x]).collect();
    let mut output = Output::default();
    let mut played = Vec::new();
    for tick in input.chunks_exact(1600) {
        output
            .push(tick, |block| {
                assert_eq!(block.len(), 256);
                played.extend_from_slice(block);
                true
            })
            .unwrap();
    }
    assert_eq!(played, input);
}
