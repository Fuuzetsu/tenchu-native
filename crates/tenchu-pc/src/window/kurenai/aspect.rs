//! Map the original GS coordinates into one player's viewport. The wider
//! camera keeps vertical framing and only changes presentation.
use crate::settings::KurenaiSplit;
use glam::{Mat4, Vec4};
use tenchu_kurenai::{game::Screen, mission::GameMode, world::World};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(in crate::window::kurenai) enum Aspect {
    #[default]
    Original,
    Wide,
}

impl super::Options {
    pub fn aspect(&self, world: &World) -> Aspect {
        let m = &world.mission;
        if self.widescreen
            && m.mode != GameMode::Preview
            && !m.in_cutscene
            && m.game.cutscene_status & 1 == 0
            && m.game.screen == Screen::Playing
            && !world
                .story
                .as_ref()
                .is_some_and(|s| s.projection().is_some())
        {
            Aspect::Wide
        } else {
            Aspect::Original
        }
    }
}

impl Aspect {
    fn dimensions(self) -> (f32, f32) {
        match self {
            Self::Original => (4., 3.),
            Self::Wide => (16., 9.),
        }
    }

    pub fn ratio(self) -> f32 {
        let (x, y) = self.dimensions();
        x / y
    }

    pub fn horizontal(self) -> f32 {
        match self {
            Self::Original => 1.,
            Self::Wide => 0.75,
        }
    }

    /// Additional native pixels exposed on each side of the 512-wide frame.
    pub fn margin(self) -> f32 {
        256. / self.horizontal() - 256.
    }

    pub fn clip(self, lens: Mat4) -> [[f32; 4]; 4] {
        let gs_to_clip = Mat4::from_cols(
            Vec4::X / 256.,
            Vec4::NEG_Y / 112.,
            Vec4::Z / 230000000.,
            Vec4::new(-2048. / 256., 2048. / 112., 0., 1.),
        );
        let mut clip = (gs_to_clip * lens).to_cols_array_2d();
        for c in &mut clip {
            c[0] *= self.horizontal();
        }
        clip
    }

    pub fn viewport(
        self,
        [width, height]: [f32; 2],
        index: usize,
        split: Option<KurenaiSplit>,
    ) -> [f32; 4] {
        let (x, y) = self.dimensions();
        let [left, top, width, height] = match split {
            None => [0., 0., width, height],
            Some(layout) => {
                // Each arrangement halves one side. Halve the side with
                // more room in units of the selected picture size.
                if layout == KurenaiSplit::Stacked
                    || layout == KurenaiSplit::Auto && width * y < height * x
                {
                    [0., height * 0.5 * index as f32, width, height * 0.5]
                } else {
                    [width * 0.5 * index as f32, 0., width * 0.5, height]
                }
            }
        };
        let scale = (width / x).min(height / y);
        [
            left + (width - scale * x) * 0.5,
            top + (height - scale * y) * 0.5,
            scale * x,
            scale * y,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{
        Settings,
        menu::{Item, Page, rows_for},
        runtime::Runtime,
    };

    #[test]
    fn kurenai_split_keeps_the_larger_view_without_moving_a_single_camera() {
        use KurenaiSplit::*;
        let portrait = [720., 1080.];
        let wide = [1920., 1080.];
        for (aspect, size, layout) in [
            (Aspect::Original, portrait, Stacked),
            (Aspect::Wide, [1024., 768.], Stacked),
            (Aspect::Original, wide, SideBySide),
            (Aspect::Wide, wide, SideBySide),
        ] {
            for index in 0..2 {
                let auto = aspect.viewport(size, index, Some(Auto));
                assert_eq!(auto, aspect.viewport(size, index, Some(layout)));
                for candidate in [SideBySide, Stacked] {
                    let other = aspect.viewport(size, index, Some(candidate));
                    assert!(auto[2] >= other[2] && auto[3] >= other[3]);
                }
            }
        }
        assert_eq!(
            Aspect::Original.viewport(portrait, 1, Some(Stacked)),
            [0., 540., 720., 540.]
        );
        assert_eq!(Aspect::Wide.viewport(wide, 1, None), [0., 0., 1920., 1080.]);
    }

    #[test]
    fn kurenai_layout_is_local_and_retro_restores_the_source_frame() {
        let mut s: Settings = serde_json::from_str("{}").unwrap();
        assert!(!s.kurenai_widescreen);
        assert_eq!(s.kurenai_hud_size, 100);
        let rows = rows_for(
            Runtime::Kurenai,
            Page::Graphics,
            &s,
            &Default::default(),
            false,
        );
        for item in [Item::KurenaiHudSize, Item::KurenaiWidescreen] {
            assert!(rows.iter().any(|r| r.item == item));
            assert!(Runtime::Darkness.unavailable(item).is_some());
            assert!(item.change_setting(&mut s, 8));
        }
        assert!(s.kurenai_widescreen && !s.rfd_widescreen);
        assert!(
            rows.iter()
                .any(|r| r.item == Item::KurenaiSplit && r.value == "Side by side")
        );
        let marker = Item::KurenaiPartnerMarker;
        assert!(rows.iter().any(|r| r.item == marker) && s.kurenai_partner_marker);
        assert!(Runtime::Darkness.unavailable(marker).is_some());
        assert!(marker.change_setting(&mut s, 1));
        assert!(Runtime::Darkness.unavailable(Item::KurenaiSplit).is_some());
        assert!(Item::KurenaiSplit.change_setting(&mut s, 1));
        assert_eq!(s.kurenai_split, KurenaiSplit::Stacked);
        assert_eq!(s.kurenai_hud_size, 125);
        s = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        s.retro = true;
        let source = s.rendering();
        assert_eq!(source.kurenai_hud_size, 100);
        assert!(!source.kurenai_widescreen);
        assert_eq!(source.kurenai_split, KurenaiSplit::Stacked);
        assert!(!source.kurenai_partner_marker);
        assert!(marker.reset_setting(&mut s) && s.kurenai_partner_marker);
        assert!(Item::KurenaiSplit.reset_setting(&mut s));
        assert_eq!(s.kurenai_split, KurenaiSplit::SideBySide);
        assert_eq!(s.kurenai_hud_size, 125);
        assert!(s.kurenai_widescreen);
        assert_eq!(
            Aspect::Wide.viewport([1920., 1200.], 0, None),
            [0., 60., 1920., 1080.]
        );
        assert_eq!(
            Aspect::Original.viewport([1920., 1080.], 0, None),
            [240., 0., 1440., 1080.]
        );
    }
}
