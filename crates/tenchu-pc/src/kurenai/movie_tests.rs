use super::Assets;
use tenchu_kurenai::{input::START, movie::Movie};

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_movie_catalog_and_logo_skip() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut files = std::collections::BTreeSet::new();
    assert!(assets.movie(0).is_err());
    assert!(assets.movie(57).is_err());
    for id in 1..=56 {
        let stream = assets.movie(id).unwrap();
        files.insert(stream.name().to_owned());
        assert_eq!(stream.display_size, [640, if id == 3 { 480 } else { 448 }]);
    }
    assert_eq!(files.len(), 50);

    let mut logo = Movie::open(&assets, 3, 100).unwrap();
    assert_eq!(logo.image().unwrap().size, [640, 480]);
    for field in 0..20 {
        // The rising edge at ten decoded pictures is too early. The
        // held button does not become another edge when the next is ready.
        let held = if field >= 17 { START } else { 0 };
        let samples = logo.tick(&assets, held).unwrap();
        assert_eq!(samples, [[0; 2]; 800]);
        assert!(!logo.finished());
        assert_eq!(logo.frame(), field / 2);
    }
    logo.tick(&assets, 0).unwrap();
    logo.tick(&assets, START).unwrap();
    assert!(logo.skipped() && logo.finished());
    assert!(logo.image().is_none());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_movie_narration_stripes_and_predicted_pictures() {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref()).unwrap()).unwrap();
    let mut narration = Movie::open(&assets, 21, 100).unwrap();
    assert_eq!(narration.display_size(), [640, 448]);
    assert_eq!(narration.image().unwrap().size, [640, 480]);
    // Each output crosses multiple channel stripes and some cross a PES boundary.
    for expected in [[813326, 809449], [1169419, 1148186], [2262983, 2244154]] {
        let pcm = narration.tick(&assets, 0).unwrap();
        let levels = std::array::from_fn(|channel| {
            pcm.iter()
                .map(|pair| i32::from(pair[channel]).abs())
                .sum::<i32>()
        });
        assert_eq!(levels, expected);
    }
    let mut title = Movie::open(&assets, 1, 0).unwrap();
    for _ in 0..61 {
        assert_eq!(title.tick(&assets, 0).unwrap(), [[0; 2]; 800]);
    }
    assert_eq!(title.frame(), 30);
    let frame = title.image().unwrap();
    let mean = std::array::from_fn(|channel| {
        frame
            .rgba
            .chunks_exact(4)
            .map(|p| u32::from(p[channel]))
            .sum::<u32>()
            / (640 * 480)
    });
    assert_eq!(mean, [11, 10, 10]);
    let tgs = Movie::open(&assets, 56, 0).unwrap();
    assert_eq!(tgs.image().unwrap().size, [640, 448]);
}
