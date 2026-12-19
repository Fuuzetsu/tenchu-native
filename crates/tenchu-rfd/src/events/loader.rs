use tenchu_assets::{
    Result,
    darkness::events::{Events, Scenes},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
enum Phase {
    #[default]
    Begin,
    WaitForArea,
    Captions,
    WaitForCaptions,
    Scene,
    WaitForScene,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Director {
    pub(super) stage: usize,
    pub(super) layout: usize,
    pub(super) route: u8,
    pub(super) music: super::score::Music,
    pub(super) film: super::playback::Film,
    voice: usize,
    pub(super) text: usize,
    pub(super) index: usize,
    loads: u16,
    cancel: bool,
    phase: Phase,
}

pub(super) enum Action {
    Wait,
    Prepare {
        capacity: u32,
        count: u8,
        bytes: u32,
    },
    Captions {
        path: String,
        offset: u32,
        bytes: u32,
    },
    Scene {
        path: String,
        bytes: u32,
        captions: bool,
    },
    Loaded {
        cancel: bool,
    },
}

pub(super) fn caption_row(stage: usize, route: u8) -> usize {
    match stage {
        8 => 8 + usize::from(route == 0),
        9 => 10 + usize::from(route == 0),
        17 => 12,
        26 => 13,
        16 | 28 => 14,
        29 => 15,
        30 => 16,
        _ => stage,
    }
}

impl Director {
    pub(super) fn start(
        &mut self,
        tables: &Events,
        stage: usize,
        layout: usize,
        route: u8,
        languages: [u16; 2],
    ) -> Result<bool> {
        *self = Self {
            stage,
            layout,
            route,
            music: std::mem::take(&mut self.music),
            voice: languages[0].into(),
            text: languages[1].into(),
            ..Default::default()
        };
        Ok(!tables.scenes(stage, layout, None)?.files.is_empty())
    }

    fn scenes<'a>(&self, tables: &'a Events) -> Result<&'a Scenes> {
        tables.scenes(self.stage, self.layout, Some(self.route))
    }

    pub(super) fn can_start_on_death(&self, tables: &Events) -> Result<bool> {
        // The death check uses the default list even on the alternate route.
        let files = &tables.scenes(self.stage, self.layout, None)?.files;
        Ok(files
            .get(self.index)
            .is_some_and(|scene| scene.flags & 1 != 0))
    }

    pub(super) fn load(
        &mut self,
        tables: &Events,
        index: usize,
        area_busy: bool,
        ready: bool,
        end: bool,
    ) -> Result<Action> {
        self.cancel |= end;
        let scenes = self.scenes(tables)?;
        let mut captions = false;
        match self.phase {
            Phase::Begin => {
                self.index = index;
                let bytes = scenes
                    .files
                    .get(index)
                    .and_then(|file| file.bytes.get(self.voice))
                    .copied()
                    .ok_or("Invalid RFD event or voice")?;
                let capacity = if self.loads == 0 {
                    scenes
                        .files
                        .iter()
                        .map(|file| file.bytes[self.voice])
                        .max()
                        .unwrap_or(0)
                } else {
                    0
                };
                self.phase = Phase::WaitForArea;
                return Ok(Action::Prepare {
                    capacity,
                    count: scenes.files.len() as u8,
                    bytes,
                });
            }
            Phase::WaitForArea if area_busy => return Ok(Action::Wait),
            Phase::WaitForArea => {
                let first = self.loads == 0;
                self.loads = self.loads.wrapping_add(1);
                self.phase = if first
                    && tables
                        .captions(self.text, caption_row(self.stage, self.route), self.layout)?
                        .bytes
                        != 0
                {
                    Phase::Captions
                } else {
                    Phase::Scene
                };
                return Ok(Action::Wait);
            }
            Phase::Captions => {
                let span =
                    tables.captions(self.text, caption_row(self.stage, self.route), self.layout)?;
                self.phase = Phase::WaitForCaptions;
                return Ok(Action::Captions {
                    path: format!(r"\CSBIN\T{}P{}TD.TCD;1", self.text, self.layout),
                    offset: span.offset,
                    bytes: span.bytes,
                });
            }
            Phase::WaitForCaptions | Phase::WaitForScene if !ready => return Ok(Action::Wait),
            Phase::WaitForCaptions => captions = true,
            Phase::Scene => {}
            Phase::WaitForScene => {
                self.phase = Phase::Begin;
                return Ok(Action::Loaded {
                    cancel: self.cancel,
                });
            }
        }
        let voice = self.voice;
        let file = &scenes.files[self.index];
        self.phase = Phase::WaitForScene;
        Ok(Action::Scene {
            path: format!(
                r"\CSBIN\C{voice:02}\PL{:02}\D{}\C{voice}{}.K2V;1",
                self.layout, scenes.directory, file.name
            ),
            bytes: file.bytes[voice],
            captions,
        })
    }
}
