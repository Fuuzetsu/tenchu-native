use super::{Resource, Segment, Snapshot};
use serde::Serialize;
use std::{any::Any, sync::Arc};
use tenchu_assets::{Result, checkpoint::Capture};

struct Cached {
    value: Box<dyn Any>,
    bytes: Arc<Resource>,
    owned_bytes: usize,
}

impl Cached {
    fn new<T: 'static>(value: T, bytes: Vec<u8>, stable: bool, owns_value: bool) -> Self {
        Self {
            owned_bytes: std::mem::size_of::<T>() + if owns_value { bytes.len() * 2 } else { 0 },
            value: Box::new(value),
            bytes: Arc::new(Resource::new(bytes, stable)),
        }
    }
}

// Address order is independent of the number of resident textures and banks.
struct Page {
    data: Arc<[u8]>,
    encoded: Arc<Resource>,
}

impl Page {
    fn encode(data: &[u8]) -> Result<Arc<Resource>> {
        let mut bytes = postcard::to_allocvec(&data.len()).map_err(|e| e.to_string())?;
        bytes.extend_from_slice(data);
        Ok(Arc::new(Resource::new(bytes, true)))
    }
}

#[derive(Default)]
pub struct Recorder {
    pages: Vec<Page>,
    page_index: usize,
    cache: Vec<Cached>,
    cursor: usize,
    output: Vec<u8>,
    segments: Vec<Segment>,
}

impl Recorder {
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn page_bytes(&mut self, bytes: &[u8]) -> Result<()> {
        let data = self
            .pages
            .get(self.page_index)
            .filter(|p| p.data.as_ref() == bytes)
            .map_or_else(|| Arc::from(bytes), |p| p.data.clone());
        self.page(&data)
    }

    pub fn begin(&mut self) {
        self.cursor = 0;
        self.page_index = 0;
        self.output.clear();
        self.segments.clear();
    }

    pub fn finish(&mut self) -> Result<Snapshot> {
        self.cache.truncate(self.cursor);
        self.pages.truncate(self.page_index);
        if self.output.len()
            + self
                .segments
                .iter()
                .map(Segment::extra_bytes)
                .sum::<usize>()
            > 512 * 1024 * 1024
        {
            return Err("State is too large for rewind".into());
        }
        Ok(Snapshot {
            data: std::mem::take(&mut self.output),
            segments: std::mem::take(&mut self.segments),
        })
    }

    pub fn bytes(&self, shared: impl Fn(usize) -> bool) -> usize {
        let extra = |resource: &Arc<Resource>| {
            if shared(Arc::as_ptr(resource) as usize) {
                0
            } else {
                resource.size()
            }
        };
        self.output.capacity()
            + self.cache.capacity() * std::mem::size_of::<Cached>()
            + self
                .cache
                .iter()
                .map(|entry| entry.owned_bytes + extra(&entry.bytes))
                .sum::<usize>()
            + self.pages.capacity() * std::mem::size_of::<Page>()
            + self
                .pages
                .iter()
                .map(|page| page.data.len() + extra(&page.encoded))
                .sum::<usize>()
    }

    pub fn recycle(&mut self, mut bytes: Vec<u8>) {
        bytes.clear();
        self.output = bytes;
    }

    fn append_cached(&mut self, stable: bool) -> Result<()> {
        if stable {
            self.segments.push(Segment::Shared {
                offset: self.output.len(),
                bytes: self.cache[self.cursor].bytes.clone(),
            });
        } else {
            self.cache[self.cursor].bytes.append(&mut self.output)?;
        }
        self.cursor += 1;
        Ok(())
    }
}

impl Capture for Recorder {
    type Error = String;

    fn value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<()> {
        self.output = postcard::to_extend(value, std::mem::take(&mut self.output))
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn shared<T: Serialize + Clone + PartialEq + 'static>(&mut self, value: &T) -> Result<()> {
        if self
            .cache
            .get(self.cursor)
            .is_none_or(|entry| entry.value.downcast_ref::<T>() != Some(value))
        {
            let bytes = postcard::to_allocvec(value).map_err(|e| e.to_string())?;
            let entry = Cached::new(value.clone(), bytes, true, true);
            if self.cursor == self.cache.len() {
                self.cache.push(entry);
            } else {
                self.cache[self.cursor] = entry;
            }
        }
        self.append_cached(true)
    }

    fn page(&mut self, data: &Arc<[u8]>) -> Result<()> {
        if let Some(page) = self.pages.get_mut(self.page_index) {
            if !Arc::ptr_eq(&page.data, data) {
                // The game also writes back identical values.
                if page.data.as_ref() != data.as_ref() {
                    page.encoded = Page::encode(data)?;
                }
                page.data = data.clone();
            }
        } else {
            self.pages.push(Page {
                data: data.clone(),
                encoded: Page::encode(data)?,
            });
        }
        self.segments.push(Segment::Shared {
            offset: self.output.len(),
            bytes: self.pages[self.page_index].encoded.clone(),
        });
        self.page_index += 1;
        Ok(())
    }

    fn words(&mut self, value: &[u16]) -> Result<()> {
        self.value(&value.len())?;
        let start = self.output.len();
        self.output.extend_from_slice(bytemuck::cast_slice(value));
        self.segments.push(Segment::Words {
            range: start..self.output.len(),
            little_endian: cfg!(target_endian = "little"),
        });
        Ok(())
    }

    fn shared_arc<T: Serialize + ?Sized + 'static>(
        &mut self,
        value: &Arc<T>,
        stable: bool,
    ) -> Result<()> {
        let matches = |entry: &Cached| {
            entry
                .value
                .downcast_ref::<Arc<T>>()
                .is_some_and(|old| Arc::ptr_eq(old, value))
        };
        if self.cache.get(self.cursor).is_none_or(|old| !matches(old)) {
            if let Some(offset) = self.cache[self.cursor..].iter().position(matches) {
                self.cache.swap(self.cursor, self.cursor + offset);
            } else {
                // New blood pages must not evict cached tracks or other retained resources.
                let bytes = postcard::to_allocvec(value).map_err(|e| e.to_string())?;
                self.cache.insert(
                    self.cursor,
                    Cached::new(value.clone(), bytes, stable, false),
                );
            }
        }
        self.append_cached(stable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rewind::History;

    #[test]
    #[ignore = "requires T2/RFD discs; extra geometry sharing and native checkpoint replay"]
    fn extra_stage_geometry_is_shared_across_native_checkpoints() -> Result<()> {
        use sha2::Digest;
        use tenchu_assets::tenchu2::{layout::Layout, registry::Registry};
        use tenchu_rfd::{Game, Pad, campaign, extra::Prepared, fixtures};
        let source_path = std::path::PathBuf::from(std::env::var_os("TENCHU2_DISC").unwrap());
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let source = crate::source::open_disc(&source_path)?;
        let preview = tenchu_rfd::extra::source::tenchu2_preview(
            &source,
            &Layout::load(&source, 189)?,
            &Registry::load(&source)?,
        )?;
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        game.advance_to_title()?;
        game.start_extra_tenchu2_mission(
            preview.map,
            &tenchu_assets::tenchu2::campaign::Campaign::load(&source)?,
            189,
            campaign::Hero::Rikimaru,
            1,
        )?;
        fixtures::wait_for_mission(
            &mut game,
            campaign::Mission {
                stage: 31,
                difficulty: 1,
                ..Default::default()
            },
        )?;
        for _ in 0..30 {
            game.tick([Some(Pad::default()), None, None, None])?;
        }
        let mut recorder = Recorder::default();
        recorder.begin();
        game.capture(&mut recorder)?;
        let saved = recorder.finish()?;
        let before = *game.state();
        let geometry = recorder
            .cache
            .iter()
            .find(|entry| entry.value.is::<Arc<Prepared>>())
            .ok_or("Prepared geometry was serialized as mutable state")?
            .bytes
            .clone();
        let pad = [
            Some(Pad {
                left: [0, 24000],
                ..Default::default()
            }),
            None,
            None,
            None,
        ];
        for _ in 0..8 {
            game.tick(pad)?;
            recorder.begin();
            game.capture(&mut recorder)?;
            let snapshot = recorder.finish()?;
            assert!(snapshot.segments.iter().any(|segment| {
                segment
                    .resource()
                    .is_some_and(|bytes| Arc::ptr_eq(bytes, &geometry))
            }));
        }
        let future = *game.state();
        recorder.begin();
        game.capture(&mut recorder)?;
        let future_hash = sha2::Sha256::digest(recorder.finish()?.bytes()?);
        game.restore(saved.decode()?)?;
        assert_eq!(*game.state(), before);
        for _ in 0..8 {
            game.tick(pad)?;
        }
        assert_eq!(*game.state(), future);
        recorder.begin();
        game.capture(&mut recorder)?;
        assert_eq!(
            sha2::Sha256::digest(recorder.finish()?.bytes()?),
            future_hash
        );
        Ok(())
    }

    #[test]
    #[ignore = "requires RFD disc; retail mission checkpoint encoding and replay"]
    fn rfd_retail_checkpoint_replay_keeps_metadata_encoding_stable() -> Result<()> {
        use sha2::Digest;
        use tenchu_rfd::{Game, Pad, campaign, fixtures};
        let path = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let mut game = Game::open(
            crate::source::open_disc(&path)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        game.advance_to_title()?;
        game.start_mission(campaign::Mission::default())?;
        fixtures::wait_for_mission(&mut game, campaign::Mission::default())?;
        let mut recorder = Recorder::default();
        recorder.begin();
        game.capture(&mut recorder)?;
        let saved = recorder.finish()?;
        let input = [Some(Pad::default()), None, None, None];
        for _ in 0..8 {
            game.tick(input)?;
        }
        recorder.begin();
        game.capture(&mut recorder)?;
        let expected = sha2::Sha256::digest(recorder.finish()?.bytes()?);
        let expected_state = *game.state();
        game.restore(saved.decode()?)?;
        for _ in 0..8 {
            game.tick(input)?;
        }
        assert_eq!(*game.state(), expected_state);
        recorder.begin();
        game.capture(&mut recorder)?;
        assert_eq!(sha2::Sha256::digest(recorder.finish()?.bytes()?), expected);
        Ok(())
    }

    #[test]
    #[ignore = "requires T1/RFD discs; full native checkpoint continuation inside a source scene"]
    fn rfd_gaisen_scene_checkpoint_replays_the_director_and_native_models() -> Result<()> {
        use sha2::Digest;
        use tenchu_assets::{
            executable::Executable, game::GameAssets, script::Language, stage::MissionAssets,
        };
        use tenchu_rfd::{
            Game, Pad, campaign,
            extra::{Prepared, source},
            fixtures,
        };
        let t1 = std::path::PathBuf::from(std::env::var_os("TENCHU_DISC").unwrap());
        let rfd = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let assets = GameAssets::open(crate::source::open_disc(&t1)?)?;
        let map = source::GaisenMap::load(&assets, 1)?;
        let source = tenchu_core::game::Game::new(
            MissionAssets::load_localized(&assets, 1, 0, 1, Language::English)?,
            &Executable::new(&assets.executable)?,
            0,
            0x1234,
        )?;
        let dialogue = tenchu_rfd::extra::Dialogue::gaisen(&assets, &source)?;
        let mut game = Game::open(
            crate::source::open_disc(&rfd)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        game.advance_to_title()?;
        game.start_extra_gaisen_mission(
            Prepared {
                name: "T1 director checkpoint fixture".into(),
                start: [0.; 4],
                surfaces: source::gaisen_surfaces(&map.terrain, "")?,
                texture_groups: Vec::new(),
                textures: Vec::new(),
                actors: Vec::new(),
                animals: Vec::new(),
            },
            source,
            campaign::Hero::Rikimaru,
            1,
        )?;
        game.set_extra_dialogue(dialogue)?;
        let input = [Some(Pad::default()), None, None, None];
        for _ in 0..2400 {
            game.tick(input)?;
            if game
                .extra_gaisen_director()
                .is_some_and(|d| d.cinematic.active && !d.cinematic.sprites.is_empty())
            {
                break;
            }
        }
        assert!(game.extra_gaisen_director().unwrap().cinematic.active);
        let mut recorder = Recorder::default();
        recorder.begin();
        game.capture(&mut recorder)?;
        let saved = recorder.finish()?;
        for _ in 0..16 {
            game.tick(input)?;
        }
        let expected = *game.state();
        let source_tick = game.extra_gaisen_director().unwrap().tick;
        recorder.begin();
        game.capture(&mut recorder)?;
        let digest = sha2::Sha256::digest(recorder.finish()?.bytes()?);
        game.restore(saved.decode()?)?;
        for _ in 0..16 {
            game.tick(input)?;
        }
        assert_eq!(*game.state(), expected);
        assert_eq!(game.extra_gaisen_director().unwrap().tick, source_tick);
        recorder.begin();
        game.capture(&mut recorder)?;
        assert_eq!(sha2::Sha256::digest(recorder.finish()?.bytes()?), digest);
        Ok(())
    }

    #[test]
    #[ignore = "requires T2/RFD discs; full checkpoint continuation with a pending mission route"]
    fn rfd_tenchu2_scene_checkpoint_replays_cast_voice_and_route() -> Result<()> {
        use sha2::Digest;
        use tenchu_rfd::{
            Game, Pad, campaign,
            extra::{Prepared, catalog, source, tenchu2},
            fixtures,
        };
        let t2 = std::path::PathBuf::from(std::env::var_os("TENCHU2_DISC").unwrap());
        let rfd = std::path::PathBuf::from(std::env::var_os("TENCHU_RFD_DISC").unwrap());
        let disc = crate::source::open_disc(&t2)?;
        let catalog = catalog::Tenchu2::load(&disc)?;
        let route = tenchu2::Route::new(&catalog, 0, 0, None)?;
        let tenchu2::Destination::Sequence(id, row) = route.destination() else {
            panic!("T2 mission must start with a sequence");
        };
        let scene = tenchu2::Scene::load(&disc, id, row.resource)?;
        let map = Prepared {
            name: "T2 scene checkpoint fixture".into(),
            start: [0.; 4],
            surfaces: source::tenchu2_surfaces(&scene.level.collision, ""),
            texture_groups: Vec::new(),
            textures: Vec::new(),
            actors: Vec::new(),
            animals: Vec::new(),
        };
        let mut game = Game::open(
            crate::source::open_disc(&rfd)?,
            None,
            Box::new(fixtures::EndMovies),
        )?;
        game.advance_to_title()?;
        game.start_extra_tenchu2_route(route)?;
        game.start_extra_tenchu2_scene(map, scene, campaign::Hero::Rikimaru, 1)?;
        let input = [Some(Pad::default()), None, None, None];
        for _ in 0..2400 {
            game.tick(input)?;
            if game
                .extra_tenchu2_scene()
                .is_some_and(|(_, state)| state.frame >= 120)
            {
                break;
            }
        }
        assert!(game.extra_tenchu2_scene().unwrap().1.frame >= 120);
        let mut recorder = Recorder::default();
        recorder.begin();
        game.capture(&mut recorder)?;
        let saved = recorder.finish()?;
        for _ in 0..16 {
            game.tick(input)?;
        }
        let expected = *game.state();
        let source_frame = game.extra_tenchu2_scene().unwrap().1.frame;
        recorder.begin();
        game.capture(&mut recorder)?;
        let digest = sha2::Sha256::digest(recorder.finish()?.bytes()?);
        game.restore(saved.decode()?)?;
        for _ in 0..16 {
            game.tick(input)?;
        }
        assert_eq!(*game.state(), expected);
        assert_eq!(game.extra_tenchu2_scene().unwrap().1.frame, source_frame);
        recorder.begin();
        game.capture(&mut recorder)?;
        assert_eq!(sha2::Sha256::digest(recorder.finish()?.bytes()?), digest);
        Ok(())
    }

    #[test]
    fn texture_expiry_and_identical_writes_keep_the_encoded_memory_page() {
        let mut recorder = Recorder::default();
        let pixels = Arc::new(vec![3u8; 128]);
        recorder.begin();
        recorder.shared_arc(&pixels, true).unwrap();
        recorder.page(&Arc::from([1, 2, 3])).unwrap();
        let first = recorder.finish().unwrap();
        recorder.begin();
        recorder.page(&Arc::from([1, 2, 3])).unwrap();
        let next = recorder.finish().unwrap();
        assert!(Arc::ptr_eq(
            first.segments[1].resource().unwrap(),
            next.segments[0].resource().unwrap()
        ));
        recorder.begin();
        recorder.page(&Arc::from([4, 5])).unwrap();
        assert_eq!(
            recorder.finish().unwrap().decode::<Vec<u8>>().unwrap(),
            [4, 5]
        );
        assert_eq!(next.decode::<Vec<u8>>().unwrap(), [1, 2, 3]);
    }

    #[test]
    fn inserting_expiring_and_reordering_resources_keeps_their_encoded_data() {
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct Tracked {
            value: u32,
            encodes: Arc<AtomicUsize>,
        }
        impl Serialize for Tracked {
            fn serialize<S: serde::Serializer>(
                &self,
                serializer: S,
            ) -> std::result::Result<S::Ok, S::Error> {
                self.encodes.fetch_add(1, Ordering::Relaxed);
                self.value.serialize(serializer)
            }
        }
        let encodes = Arc::new(AtomicUsize::new(0));
        let resources: Vec<_> = (0..11)
            .map(|value| {
                Arc::new(Tracked {
                    value,
                    encodes: encodes.clone(),
                })
            })
            .collect();
        let orders = [
            vec![0, 1, 2, 3, 4, 5, 6, 7],
            vec![1, 2, 3, 4, 5, 6, 7],
            vec![7, 6, 5, 4, 3, 2, 1],
            vec![7, 6, 4, 3, 2, 1, 8],
            vec![8, 1, 2, 3, 4, 6, 7],
            vec![9, 8, 1, 2, 3, 4, 6, 7],
            vec![9, 8, 1, 2, 10, 3, 4, 6, 7],
            vec![10, 9, 7, 6, 4, 3, 2, 1, 8],
            vec![9, 7, 6, 4, 3, 2, 1, 8],
            vec![],
        ];
        let expected_encodes = [8, 8, 8, 9, 9, 10, 11, 11, 11, 11];
        let mut history = History::default();
        for (tick, order) in orders.iter().enumerate() {
            let tick = tick as u64;
            history.recorder.begin();
            history.recorder.value(&tick).unwrap();
            history.recorder.value(&order.len()).unwrap();
            for &index in order {
                history
                    .recorder
                    .shared_arc(
                        &resources[index],
                        !matches!((tick, index), (5, 9) | (6, 10)),
                    )
                    .unwrap();
            }
            let snapshot = history.recorder.finish().unwrap();
            assert_eq!(history.recorder.cache.len(), order.len());
            history.push(tick, 2, snapshot, None).unwrap();
            assert_eq!(
                encodes.load(Ordering::Relaxed),
                expected_encodes[tick as usize],
                "tick {tick}"
            );
        }
        for (tick, order) in orders.into_iter().enumerate() {
            let expected: Vec<_> = order
                .into_iter()
                .map(|index| resources[index].value)
                .collect();
            let restored: (u64, Vec<u32>) = history.snapshot(tick).unwrap().decode().unwrap();
            assert_eq!(restored, (tick as u64, expected));
        }
    }

    #[test]
    fn shared_resources_packed_words_and_variable_segments_survive_eviction_and_branching() {
        let mut history = History::default();
        let mut resource = Arc::new(vec![19u32; 20_000]);
        let mut expected = Vec::new();
        for tick in 0..120 {
            let prefix = vec![tick as u8; tick % 9];
            let words: Vec<_> = (0..=u16::MAX).step_by(7).skip(tick % 3).collect();
            if tick % 40 == 0 {
                Arc::make_mut(&mut resource)[tick] += 1;
            }
            let recorder = &mut history.recorder;
            recorder.begin();
            recorder.value(&prefix).unwrap();
            recorder.words(&words).unwrap();
            recorder.shared_arc(&resource, true).unwrap();
            recorder.value(&tick).unwrap();
            let snapshot = recorder.finish().unwrap();
            let bytes = postcard::to_allocvec(&(&prefix, &words, &resource, tick)).unwrap();
            assert_eq!(snapshot.bytes().unwrap(), bytes);
            expected.push(bytes);
            history.push(tick as u64, 2, snapshot, None).unwrap();
        }
        assert!(history.entries.len() <= 61);
        assert!(history.shared.len() <= 3);
        let unshared: usize = history
            .entries
            .iter()
            .map(|e| expected[e.tick as usize].len())
            .sum();
        assert!(history.bytes < unshared / 2);
        let weak = Arc::downgrade(
            history
                .entries
                .front()
                .unwrap()
                .segments
                .iter()
                .find_map(Segment::resource)
                .unwrap(),
        );
        for index in (0..history.entries.len()).rev().chain([5, 20, 2, 35]) {
            let tick = history.entries[index].tick as usize;
            assert_eq!(
                history.snapshot(index).unwrap().bytes().unwrap(),
                expected[tick]
            );
        }
        let before = history.bytes;
        history.branch(20).unwrap();
        assert!(history.bytes < before);
        history
            .push(120, 2, Snapshot::encode(&42u64).unwrap(), None)
            .unwrap();
        assert_eq!(
            history
                .snapshot(history.entries.len() - 1)
                .unwrap()
                .decode::<u64>()
                .unwrap(),
            42
        );
        history.trim(0, 100);
        assert_eq!(history.entries.len(), 1);
        assert!(history.shared.is_empty());
        assert!(history.bytes <= 100);
        history.clear();
        assert!(weak.upgrade().is_none());
        assert_eq!(history.bytes, 0);
    }
}
