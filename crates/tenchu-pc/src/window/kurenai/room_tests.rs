use super::Residency;
use crate::capture;
use glam::Vec3;
use tenchu_assets::{Result, kurenai::player::Hero};
use tenchu_kurenai::streaming::rooms::room_slots;
use tenchu_kurenai::{
    Assets,
    mission::Mission,
    player::Control,
    save::Save,
    world::{ActorEdit, World},
};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_partner_room_directories() -> Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let mut totals = Vec::new();
    for episode in [0, 3, 5, 7, 9, 11, 13, 15] {
        let stage = assets.stage(episode)?;
        let layout = assets.scenery_layout(&stage)?;
        let grid = &stage.events[0];
        let mut totals_for_stage = (0, 0);
        for id in 1..32 {
            let Some(bounds) = grid.regions(|b| b == id).into_iter().next() else {
                continue;
            };
            let point = std::array::from_fn(|i| {
                (bounds.low[i].max(-100_000.) + bounds.high[i].min(100_000.)) * 0.5
            });
            assert_eq!(grid.lookup(point), id as u8);
            let room = layout.visibility(&stage, point, 0, 0, 0);
            let empty = room_slots(&layout, Residency::default(), episode, room);
            assert!(layout.accepts(&empty));
            let models = |slots: &Residency| {
                layout
                    .visible_models(slots, room.background)
                    .map(|m| (m.model, m.file))
                    .collect::<Vec<_>>()
            };
            let expected = models(&empty);
            assert!(!expected.is_empty());
            let initial = layout.initial();
            let from_start = room_slots(&layout, initial, episode, room);
            if from_start != initial {
                assert_eq!(models(&from_start), expected);
            } else {
                let active = models(&from_start);
                assert!(expected.iter().all(|k| active.contains(k)));
            }
            totals_for_stage.0 += 1;
            totals_for_stage.1 += expected.len();
            if episode == 15 && id == 13 {
                assert_eq!(expected, [(0, 12), (8, 12)]);
                let alternate = room_slots(&layout, Residency::default(), 17, room);
                assert_eq!(models(&alternate), [(0, 13), (8, 13)]);
                assert_eq!(room_slots(&layout, alternate, 16, room), alternate);
            }
        }
        totals.push(totals_for_stage);
    }
    // Distinct nonzero room IDs and visible slot writes across STG00..07.
    assert_eq!(
        totals,
        [
            (18, 106),
            (4, 36),
            (20, 120),
            (13, 96),
            (19, 107),
            (14, 139),
            (15, 132),
            (12, 58)
        ]
    );
    Ok(())
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384, and a graphics adapter"]
fn kurenai_disc_partner_remote_scenery() -> Result<()> {
    use super::super::Graphics;
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let save = Save::default();
    let mut w = save
        .loadout(Hero::Rin)
        .load_world(&assets, 0, Mission::new(0, 1), &save)?;
    w.enable_coop(&assets, 0)?;
    w.story = None;
    w.mission.game.cutscene_status = 0;
    w.mission.game.cutscene_mode = 0;
    w.mission.game.hidden = false;
    for _ in 0..12 {
        w.tick_coop(
            [&Default::default(), &Default::default()],
            [Control::default(); 2],
            &mut || 7,
        )?;
    }
    w.mission.game.fade.alpha = 0.;
    let initial = w.streaming.resident;
    assert_eq!(initial.file(2), Some(0));
    let later = assets.stage(1)?;
    let loaded = assets.scenery_layout(&later)?.initial();
    assert_eq!(loaded.file(2), Some(3));
    let destination = Vec3::from_array(later.start.position);
    assert_eq!(w.stage.events[0].lookup(w.player.actor.position.into()), 1);
    assert_eq!(w.stage.events[0].lookup(destination.into()), 11);
    w.edit_actor(1, ActorEdit::Move(destination))?;
    let random = w.mission.random;
    let mut g = pollster::block_on(async {
        let adapter = wgpu::Instance::default()
            .request_adapter(&Default::default())
            .await
            .unwrap();
        Graphics::new(&adapter, wgpu::TextureFormat::Rgba8Unorm).await
    })?;
    let render = |g: &mut Graphics, w: &World, view: Option<usize>, tag: &str| -> Result<_> {
        g.options.network_view = view;
        let width = if view.is_none() { 768 } else { 384 };
        let target = g.gpu.capture_target([width, 288]);
        g.draw(&assets, w, &target)?;
        if !tag.is_empty()
            && let Some(path) = std::env::var_os("TENCHU_MODEL_REVIEW")
        {
            capture::read_image(
                &g.gpu.device,
                &g.gpu.queue,
                &target,
                &std::path::Path::new(&path).join(format!("kurenai-rooms-{tag}.png")),
            )?;
        }
        capture::read_pixels(&g.gpu.device, &g.gpu.queue, &target)
    };
    let split = render(&mut g, &w, None, "split")?;
    let remote = render(&mut g, &w, Some(1), "remote")?;
    assert_eq!(w.streaming.resident, initial);
    assert_eq!(w.mission.random, random);
    // With the lead in the same cell, both cameras retain the source's
    // partial bank state. Keep the models and camera transforms fixed.
    let start = w.player.actor.position;
    w.player.actor.position = destination;
    let before = render(&mut g, &w, Some(1), "stale")?;
    let changed = remote
        .chunks_exact(4)
        .zip(before.chunks_exact(4))
        .filter(|(a, b)| a[..3] != b[..3])
        .count();
    assert!(changed > 10_000, "{changed} pixels");
    // The next mission starts in this same building with its native
    // files already loaded. The partner's view must match it exactly.
    w.streaming.resident = loaded;
    let native = render(&mut g, &w, Some(1), "native")?;
    assert!(remote == native);
    w.player.actor.position = start;
    // P1 now needs the starting room after their banks were evicted.
    let swapped = render(&mut g, &w, None, "swapped")?;
    assert!(split == swapped);
    let p = w.partner.as_mut().unwrap();
    for _ in 0..60 {
        p.fog
            .tick(&w.display.environment, [4000., -1000., -10500.], None);
    }
    let indoor = render(&mut g, &w, None, "fog")?;
    let mut changed = 0;
    for (a, b) in split
        .chunks_exact(768 * 4)
        .zip(indoor.chunks_exact(768 * 4))
    {
        assert_eq!(&a[..384 * 4], &b[..384 * 4]);
        changed += a.iter().zip(b).filter(|(x, y)| x != y).count();
    }
    assert!(changed > 1000, "{changed} changed channels");
    assert_eq!(w.streaming.resident, loaded);
    assert_eq!(w.mission.random, random);

    // The two rooms assign slot 9 to different files. Look at the river
    // with P2's viewport and keep both transforms fixed for the comparison.
    w.streaming.resident = initial;
    let before = w.streaming.animations.clone();
    w.tick_coop([&Default::default(); 2], [Control::default(); 2], &mut || 7)?;
    let scene = assets.scenery(&w.stage)?;
    let river = scene
        .chunks
        .iter()
        .find(|m| (m.file, m.model) == (3, 9))
        .unwrap();
    let view = super::super::material_tests::water_view(&river.batches[0]);
    g.options.cinematic[1] = Some((view, 360.));
    let active = render(&mut g, &w, Some(1), "river")?;
    let active_clocks = std::mem::replace(&mut w.streaming.animations, before);
    let stale = render(&mut g, &w, Some(1), "frozen")?;
    let changed = active
        .chunks_exact(4)
        .zip(stale.chunks_exact(4))
        .filter(|(a, b)| a[..3] != b[..3])
        .count();
    assert!(changed > 100, "{changed} pixels");
    w.streaming.animations = active_clocks;
    assert!(render(&mut g, &w, Some(1), "")? == active);
    Ok(())
}
