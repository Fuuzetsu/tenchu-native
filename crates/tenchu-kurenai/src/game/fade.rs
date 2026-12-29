//! The last fade update sets the exact endpoint. FadeCheck waits for this
//! tick, including when the preceding tick decremented count to zero.
#[derive(Default, Debug, serde::Serialize, serde::Deserialize)]
pub struct Fade {
    pub remaining: i32,
    pub mode: u32,
    pub color: u32,
    pub alpha: f32,
    change: f32,
    opaque: bool,
    models_hidden: bool,
}

impl Fade {
    pub fn start(&mut self, frames: i32, mode: u32, color: u32) {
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

    pub fn finished(&self) -> bool {
        self.remaining < 0
    }

    pub fn tick(&mut self, paused: bool) -> i32 {
        // Model requests and enemy sight read glbFadeAlpha. This
        // register is written at the end of the screen effects pass,
        // after all tasks and the model list for this field.
        self.models_hidden = self.opaque;
        if !paused {
            if self.remaining > 0 {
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
