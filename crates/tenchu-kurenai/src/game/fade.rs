//! The last fade update sets the exact endpoint. FadeCheck waits for this
//! tick, including when the preceding tick decremented count to zero.
const TECHNIQUE_FIELDS: u8 = 15;

#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Fade {
    pub remaining: i32,
    pub mode: u32,
    pub color: u32,
    pub alpha: f32,
    change: f32,
    opaque: bool,
    models_hidden: bool,
    // Co-op presentation is saved in the optional world checkpoint extension.
    #[serde(skip)]
    pub(crate) technique: [u8; 2],
}

impl Fade {
    pub fn start(&mut self, frames: i32, mode: u32, color: u32) {
        self.technique = [0; 2];
        self.remaining = frames;
        self.mode = mode;
        self.color = color;
        let out = mode & 0x40000000 != 0;
        self.change = if mode & 0x80000000 != 0 {
            if out {
                self.alpha = 0.0;
                64.0 / frames as f32
            } else {
                self.alpha = 64.0;
                -64.0 / frames as f32
            }
        } else if out {
            (128.0 - self.alpha) / frames as f32
        } else {
            self.alpha = 128.0;
            -128.0 / frames as f32
        };
    }

    pub(crate) fn start_technique(&mut self, mode: u32, player: Option<usize>) {
        let mut remaining = self.technique;
        self.start(i32::from(TECHNIQUE_FIELDS), mode, 0);
        if let Some(timer) = player.and_then(|id| remaining.get_mut(id)) {
            *timer = TECHNIQUE_FIELDS;
            self.technique = remaining;
        }
    }

    pub(crate) fn valid_technique(&self, remaining: [u8; 2]) -> bool {
        let latest = remaining[0].max(remaining[1]);
        (1..=TECHNIQUE_FIELDS).contains(&latest)
            && i32::from(latest) == self.remaining
            && matches!(self.mode, 0x20000000 | 0x20000001)
            && self.color == 0
    }

    /// The source fade stays global for FadeCheck, enemy sight and model requests.
    /// A co-op player's technique transition covers just their viewport.
    pub fn view_alpha(&self, player: usize) -> f32 {
        let remaining = self.technique[player];
        if self.technique == [0; 2] || i32::from(remaining) == self.remaining {
            self.alpha
        } else if remaining == 0 {
            0.
        } else {
            // The other view started a later fade. Preserve scEffectFade's
            // sequence of single-precision additions for the earlier one.
            (remaining..TECHNIQUE_FIELDS).fold(128., |alpha, _| alpha + self.change)
        }
    }

    pub fn finished(&self) -> bool {
        self.remaining < 0
    }

    pub fn tick(&mut self, paused: bool) -> i32 {
        // Model requests and enemy sight read glbFadeAlpha. This
        // register is written at the end of the screen effects pass,
        // after all tasks and the model list for this field.
        self.models_hidden = self.opaque;
        if self.remaining <= 0 {
            self.technique = [0; 2];
        }
        if !paused {
            if self.remaining > 0 {
                for timer in &mut self.technique {
                    *timer = timer.saturating_sub(1);
                }
                self.remaining -= 1;
                self.alpha += self.change;
            } else if self.remaining == 0 {
                self.alpha = if self.mode & 0x20000000 != 0 {
                    0.0
                } else if self.mode & 0x80000000 != 0 {
                    64.0
                } else {
                    128.0
                };
                self.remaining -= 1;
            }
        }
        let alpha = (0.5 + self.alpha) as i32;
        self.opaque = alpha == 128;
        alpha
    }

    pub fn models_hidden(&self) -> bool {
        self.models_hidden
    }

    pub(crate) fn opaque(&self) -> bool {
        self.opaque
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlapping_techniques_preserve_both_views_across_pauses() {
        let mut fade = Fade::default();
        let mut reference = [Fade::default(), Fade::default()];
        for t in 0..24 {
            if t == 0 || t == 4 {
                let owner = usize::from(t == 4);
                let mode = if t == 4 { 0x20000001 } else { 0x20000000 };
                fade.start_technique(mode, Some(owner));
                reference[owner].start(15, mode, 0);
            }
            let paused = matches!(t, 3 | 9 | 11);
            fade.tick(paused);
            for (player, solo) in reference.iter_mut().enumerate() {
                if t < 4 && player == 1 {
                    assert_eq!(fade.view_alpha(player), 0.);
                    continue;
                }
                solo.tick(paused);
                assert_eq!(fade.view_alpha(player).round(), solo.alpha.round());
            }
            let latest = &reference[usize::from(t >= 4)];
            assert_eq!(fade.alpha, latest.alpha);
            assert_eq!(fade.finished(), latest.finished());
        }
    }

    #[test]
    fn a_shared_fade_replaces_both_camera_transitions() {
        let mut fade = Fade::default();
        fade.start_technique(0x20000000, Some(1));
        fade.tick(false);
        fade.start(15, 0x40000000, 0);
        fade.tick(false);
        assert_eq!([0, 1].map(|i| fade.view_alpha(i)), [fade.alpha; 2]);
    }

    #[test]
    fn request_filter_reads_the_last_submitted_fade() {
        let mut fade = Fade::default();
        fade.start(1, 0x40000000, 0);
        assert_eq!(fade.tick(false), 128);
        assert!(!fade.models_hidden());
        fade.start(2, 0x20000000, 0);
        assert!(fade.opaque());
        assert_eq!(fade.tick(false), 64);
        assert!(fade.models_hidden());
        assert!(!fade.opaque());
        assert_eq!(fade.tick(true), 64);
        assert!(!fade.models_hidden());
    }

    #[test]
    fn replacing_fade_out_starts_at_current_opacity() {
        let mut fade = Fade::default();
        fade.start(4, 0x20000000, 0);
        assert_eq!(fade.tick(true), 128);
        assert_eq!(fade.tick(false), 96);
        fade.start(2, 0x40000000, 0);
        assert_eq!(fade.tick(false), 112);
        assert_eq!(fade.tick(false), 128);
        assert!(!fade.finished());
        assert_eq!(fade.tick(false), 128);
        assert!(fade.finished());
    }
}
