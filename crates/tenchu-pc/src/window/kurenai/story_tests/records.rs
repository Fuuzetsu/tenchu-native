//! JP result labels and the record stored by the subsequent card dialog.
use super::*;
use tenchu_kurenai::input::RIGHT;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_all_missions_detection_and_equal_scores() -> Result<()> {
    let root = std::env::temp_dir().join(format!("tenchu-krn-records-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let disc = assets()?;
    let card = root.join(CARD_FILE);
    let request = Request {
        mode: GameMode::AllMissions,
        episode: 0,
        hero: Hero::Rin,
        layout: 2,
        difficulty: 2,
    };
    let shorter = (20 * 60 + 8) * 60;
    // Same point total on each visit. Display and save cap at 59:59.9,
    // and the fifth extra field in the last trial is below save precision.
    for (ticks, label, record, improved) in [
        (216000, b"59:44", 215994, true),
        (shorter, b"19:53", shorter, true),
        (shorter + 5, b"19:53", shorter, false),
    ] {
        let mut c = Campaign::with_disc(Arc::clone(&disc), Storage::at(card.clone()), None, false)?;
        c.start(request, c.save.loadout(request.hero))?;
        let m = &mut c.world_mut().unwrap().mission;
        m.score.start_detection(0, 0);
        m.stage_ticks = ticks;
        c.leave(Exit::Results)?;
        c.load_art()?;
        advance(&mut c, 0, 60)?;
        for button in [CIRCLE, RIGHT, DOWN, DOWN, DOWN] {
            advance(&mut c, button, 1)?;
        }
        let Process::Results(r, _) = &c.process else {
            unreachable!()
        };
        let s = &r.score;
        assert_eq!(
            (s.penalty_seconds, s.detection_penalty, s.total, s.rank()),
            (999, -999, -849, 0)
        );
        assert!(r.panel.detail);
        assert_eq!(r.panel.scroll_y, -96);
        let art = c.art.as_ref().unwrap();
        let uv: Vec<_> = r
            .draw(art)
            .iter()
            .filter(|q| {
                q.glyph
                    && q.page == art.page(29)
                    && q.xy[0][1] == 124.
                    && (336. ..396.).contains(&q.xy[0][0])
            })
            .map(|q| q.uv[0])
            .collect();
        assert_eq!(
            uv,
            label.map(|ch| {
                let [col, row] = art.results.font[usize::from(ch - b' ')];
                [12. * f32::from(col) + 0.5, 56. + 16. * f32::from(row) + 0.5]
            })
        );
        assert_eq!(select_result(&mut c, CIRCLE)?, improved);
        commit_save(&mut c)?;
        let row = &c.storage.load()?.unwrap().game.missions[0];
        assert_eq!(row.rank[0][2][2], 0);
        assert_eq!(row.score[0][2][2], -849);
        assert_eq!(row.time[0][2][2], record as i32);
        assert_eq!(row.rank[1][2][2], -1);
        assert_eq!(row.rank[0][1][2], -1);
        assert_eq!(row.rank[0][2][1], -1);
    }
    fs::remove_dir_all(root).unwrap();
    Ok(())
}
