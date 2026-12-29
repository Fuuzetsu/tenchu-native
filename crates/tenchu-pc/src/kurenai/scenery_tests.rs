use super::Assets;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scenery_layouts() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut maps = std::collections::BTreeMap::new();
    for episode in (0..=17).chain(19..=39) {
        let stage = assets.stage(episode).unwrap();
        let layout = assets.scenery_layout(&stage).unwrap();
        let mut resident = layout.initial();
        for request in &stage.initial {
            assert_eq!(resident.block(request.bank), Some(request.block));
            assert_eq!(resident.file(request.bank), Some(request.file));
        }
        maps.insert(
            stage.background,
            (0..24).filter(|&i| layout.contains(i)).count(),
        );
        match episode {
            0 => {
                assert_eq!(resident.block(8), Some(100));
                assert_eq!(resident.block(9), Some(110));
                assert!(!resident.load(&layout, 2, 0, 0, u32::MAX));
                assert_eq!(resident, layout.initial());
                let extra = (1 << 8) | (1 << 9) | (1 << 10);
                assert!(resident.load(&layout, 2, 3, 3, extra));
                assert_eq!(resident.block(10), Some(123));
                assert!(resident.load(&layout, 2, 7, 7, extra));
                assert_eq!(resident.block(10), None);
                assert_eq!(resident.block(8), Some(107));
                assert_eq!(resident.block(6), Some(101));
            }
            3 => {
                let entries = layout.entries(3);
                assert_eq!(entries.len(), 4);
                assert_eq!(entries[2].model, 12);
                assert_eq!(entries[3].model, 12);
                resident.install(&entries[2]);
                assert_ne!(resident, layout.initial());
                resident.install(&entries[3]);
                assert_eq!(resident, layout.initial());
            }
            16 => {
                assert!(resident.load(&layout, 0, 12, 12, 0));
                assert!(!resident.load(&layout, 0, 13, 12, 0));
                assert_eq!(resident.file(0), Some(12));
                resident.evict(1);
                assert!(resident.load(&layout, 0, 13, 12, 0));
                assert_eq!(resident.file(0), Some(13));
            }
            _ => {}
        }
    }
    assert_eq!(maps.len(), 17);
    assert_eq!(maps.values().sum::<usize>(), 79);
}
