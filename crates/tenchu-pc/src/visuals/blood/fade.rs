use super::*;
use tenchu_core::effects::Graphic;

impl Kind {
    pub(super) fn base(self) -> Self {
        match self {
            Self::TimedGround { .. } => Self::Ground,
            Self::TimedDeath { player, .. } => Self::Death { player },
            other => other,
        }
    }

    pub(super) fn opacity(self, tick: u64) -> f32 {
        match self {
            Self::TimedGround { started, ticks } | Self::TimedDeath { started, ticks, .. } => {
                tenchu_core::effects::blood_opacity(tick, started, ticks)
            }
            Self::Trail { started, ticks, .. } if ticks != 0 => {
                tenchu_core::effects::blood_opacity(tick, started, ticks)
            }
            _ => 1.0,
        }
    }

    pub(super) fn timed(self) -> bool {
        matches!(self, Self::TimedGround { .. } | Self::TimedDeath { .. })
            || matches!(self, Self::Trail {ticks,..} if ticks != 0)
    }
}

impl Blood {
    pub(super) fn retain_at(&mut self, mut mark: Mark, limit: usize, started: u64) -> bool {
        if self.settings.timed_original() {
            let ticks = self.settings.fade_seconds.min(60) * 30;
            mark.1 = match mark.1 {
                Kind::Ground if self.settings.ground.uses_original() => {
                    Kind::TimedGround { started, ticks }
                }
                Kind::Death { player } if self.settings.death.uses_original() => Kind::TimedDeath {
                    started,
                    ticks,
                    player,
                },
                other => other,
            };
            if matches!(mark.1, Kind::TimedGround { .. }) {
                for vertex in mark.0.iter_mut().flat_map(|patch| &mut patch.vertices) {
                    vertex.opacity = 1.0;
                }
            }
        }
        if mark.1.opacity(self.tick.unwrap_or(started)) > 0.0 {
            self.marks.insert(mark, limit, self.settings.vertex_limit())
        } else {
            false
        }
    }

    pub(super) fn expire(&mut self) {
        let tick = self.tick.unwrap_or_default();
        self.clouds.retain(|c| {
            tick.saturating_sub(c.started) < u64::from(self.settings.water_seconds) * 30
        });
        self.marks
            .retain_attached(|mark| mark.1.opacity(tick) > 0.0);
        self.original.retain(|sprite| match sprite.graphic {
            Graphic::TimedBlood { started, ticks, .. } => {
                tenchu_core::effects::blood_opacity(tick, started, ticks) > 0.0
            }
            _ => true,
        });
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn append_temporary_ground(&self, vertices: &mut Vec<Vertex>) {
        for (_, mark) in &self.marks.attached {
            if !mark.1.timed() {
                continue;
            }
            let opacity = mark.1.opacity(self.tick.unwrap_or_default());
            for patch in &mark.0 {
                vertices.extend(patch.vertices.iter().map(|v| Vertex {
                    opacity: v.opacity * opacity,
                    ..*v
                }));
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn temporary_ground_geometry(&self) -> Geometry {
        let mut vertices = Vec::new();
        self.append_temporary_ground(&mut vertices);
        let count = vertices.len() as u32;
        Geometry {
            vertices,
            batches: vec![Batch {
                blend: 5,
                range: 0..count,
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(kind: Kind) -> Mark {
        Mark(
            vec![Patch {
                vertices: vec![
                    Vertex {
                        opacity: 0.9,
                        ..Vertex::zeroed()
                    };
                    6
                ],
                ..Default::default()
            }],
            kind,
        )
    }

    fn timed() -> Blood {
        Blood {
            tick: Some(100),
            settings: settings::Blood {
                fade_seconds: 2,
                model_stains: true,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn temporary_blood_saves_and_rewinds_its_original_expiry() {
        let mut blood = timed();
        for kind in [Kind::Ground, Kind::Death { player: false }, Kind::Body] {
            blood.retain(mark(kind), 32);
        }
        blood.original.push_back(tenchu_core::effects::Billboard {
            gore_source: None,
            graphic: Graphic::TimedBlood {
                sprite: 1,
                started: 100,
                ticks: 60,
            },
            position: Default::default(),
            scale: [4096; 2],
            color: [128; 3],
            rotation: 0,
        });
        blood.tick = Some(130);
        blood.expire();
        let saved = postcard::to_allocvec(&blood).unwrap();
        let mut recorder = crate::rewind::Recorder::default();
        blood.capture(&mut recorder).unwrap();
        let rewind = recorder.finish().unwrap();
        assert_eq!(rewind.bytes().unwrap(), saved);
        for mut restored in [
            postcard::from_bytes::<Blood>(&saved).unwrap(),
            rewind.decode().unwrap(),
        ] {
            assert_eq!(restored.marks.len(), 3);
            let mut vertices = Vec::new();
            restored.append_attached(&View::default(), |_| None, &mut vertices);
            assert_eq!(vertices.len(), 12);
            assert!(vertices[..6].iter().all(|v| v.opacity == 0.5));
            assert!(vertices[6..].iter().all(|v| v.opacity == 0.45));
            for _ in 0..10 {
                restored.expire();
            }
            assert_eq!(
                postcard::to_allocvec(&restored).unwrap(),
                saved,
                "paused presentation advanced time"
            );
            restored.tick = Some(160);
            restored.expire();
            assert_eq!(
                restored.marks.len(),
                1,
                "temporary marks did not expire or body stain was removed"
            );
            assert_eq!(restored.marks.vertices, 6);
            assert!(restored.original.is_empty());
        }
    }

    #[test]
    fn sustained_temporary_blood_is_bounded_and_releases_expired_geometry() {
        let mut blood = timed();
        for tick in 100..600 {
            blood.tick = Some(tick);
            blood.expire();
            for _ in 0..20 {
                blood.retain(mark(Kind::Ground), 32);
            }
            assert!(blood.marks.len() <= 32);
            assert!(blood.marks.vertices <= 32 * 6);
        }
        blood.tick = Some(660);
        blood.expire();
        assert!(blood.marks.is_empty());
        assert_eq!(blood.marks.vertices, 0);
        assert!(blood.marks.attached.is_empty());
        blood.retain_at(mark(Kind::Ground), 32, 100);
        assert!(
            blood.marks.is_empty(),
            "a delayed native presentation revived an expired event"
        );
    }

    #[test]
    fn retention_modern_and_clear_keep_their_existing_meanings() {
        let mut blood = timed();
        blood.retain(mark(Kind::Ground), 32);
        let mut settings = blood.settings;
        settings.retain_original = true;
        blood.configure(&settings);
        assert!(blood.marks.is_empty());
        blood.retain(mark(Kind::Ground), 32);
        blood.tick = Some(10_000);
        blood.expire();
        assert_eq!(blood.marks.len(), 1);
        settings.retain_original = false;
        settings.ground = BloodStyle::Modern;
        blood.configure(&settings);
        blood.retain(mark(Kind::Ground), 32);
        blood.tick = Some(20_000);
        blood.expire();
        assert_eq!(blood.marks.len(), 1);
        blood.clear();
        assert!(blood.marks.is_empty());
        assert_eq!(blood.marks.vertices, 0);
    }

    #[test]
    #[ignore = "requires TENCHU_DISC; actual T1 fade transition, both artwork styles and surface/billboard retention, independent of gameplay"]
    fn temporary_t1_blood_uses_source_fade_onset_and_preserves_gameplay() {
        let assets = tenchu_assets::game::GameAssets::open(
            crate::source::open_disc(std::env::var_os("TENCHU_DISC").unwrap().as_ref()).unwrap(),
        )
        .unwrap();
        let game = crate::session::Options::default().load(&assets).unwrap();
        let models =
            Models::build(&game.mission, &Default::default(), &Default::default()).unwrap();
        let surfaces = Surfaces::new(&render_mesh::stage(
            &game.mission,
            &game.math,
            Some(&models),
        ));
        for style in [BloodStyle::Original, BloodStyle::OriginalHd] {
            for conform in [false, true] {
                let mut game = crate::session::Options::default().load(&assets).unwrap();
                game.events = Default::default();
                game.effects = Default::default();
                let settings = settings::Blood {
                    fade_seconds: 2,
                    ground: style,
                    conform_retained: conform,
                    ..Default::default()
                };
                let mut blood = Blood::default();
                blood.tick(&game, &models, &surfaces, &settings, None);
                game.effects.slots[0] = Some(Effect::Blood(tenchu_core::effects::Blood {
                    hint: None,
                    position: game.player().position,
                    velocity: [0; 3],
                    scale: 18000,
                    rotation: 57 * 4096,
                    time: 2,
                    brightness: 128,
                    sprite: 1,
                    mode: 2,
                    gore: false,
                }));
                let mut started = None;
                for _ in 0..100 {
                    game.step(0).unwrap();
                    let before = postcard::to_allocvec(&game).unwrap();
                    blood.tick(&game, &models, &surfaces, &settings, None);
                    assert_eq!(postcard::to_allocvec(&game).unwrap(), before);
                    let count = blood.marks.len() + blood.original.len();
                    if count != 0 && started.is_none() {
                        started = Some(game.tick);
                    }
                    if let Some(started) = started {
                        assert_eq!(count, usize::from(game.tick - started < 60));
                    }
                }
                assert!(
                    started.is_some(),
                    "{style:?} conform={conform} never retained the source splat"
                );
            }
        }
    }
}
