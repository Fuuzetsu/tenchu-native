//! SLPS-25384 physical pad edges across the two local inventory pages.
use super::*;
use tenchu_kurenai::input::Pad;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_coop_item_port_handoff() -> Result<()> {
    let mut c = Campaign::with_disc(assets()?, Storage::volatile(), None, true)?;
    open_story(&mut c, 0, 1)?;
    let mut pads = Pads::default();
    let blank = [Some(Pad::default()); 2];
    for _ in 0..10 {
        c.read(&mut pads, blank);
        c.tick(&mut pads.ports, &mut || 7)?;
    }
    let start = Some(Pad {
        buttons: START,
        ..Default::default()
    });
    let take = Some(Pad {
        buttons: CIRCLE,
        ..Default::default()
    });
    // Story and the lead's bag remain on port zero.
    c.read(&mut pads, [blank[0], start]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert!(c.events.is_empty());
    c.read(&mut pads, [start, blank[1]]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(22)]);
    for _ in 0..80 {
        c.read(&mut pads, blank);
        c.tick(&mut pads.ports, &mut || 7)?;
    }
    assert_eq!(c.process.page(), Some(Page::Items));

    // The partner takes one item. The lead moves left on the next
    // field while the partner's Circle is still buffered.
    c.read(&mut pads, [blank[0], take]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(30)]);
    let left = Some(Pad {
        left: [0, 127],
        ..Default::default()
    });
    c.read(&mut pads, [left, blank[1]]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(21)]);
    for _ in 0..3 {
        c.read(&mut pads, blank);
        c.tick(&mut pads.ports, &mut || 7)?;
    }
    // Four fields later P2 confirms as the buffered left selects rice.
    c.read(&mut pads, [blank[0], take]);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(30)]);
    c.read(&mut pads, [start, blank[1]]);
    assert_ne!(pads.ports[1].digital.buffered & CIRCLE, 0);
    c.tick(&mut pads.ports, &mut || 7)?;
    assert_eq!(c.events, [menu::Event::AutoSound(22)]);
    for _ in 0..90 {
        c.read(&mut pads, blank);
        c.tick(&mut pads.ports, &mut || 7)?;
        if !matches!(c.process, Process::Menu(_)) {
            break;
        }
    }
    wait_for_world(&mut c)?;
    let w = c.world().unwrap();
    let other = w.partner.as_ref().unwrap();
    assert_eq!(w.player.actor.inventory.count(10001), 0);
    assert_eq!(other.player.actor.inventory.count(10001), 1);
    assert_eq!(other.player.actor.inventory.count(10008), 1);
    Ok(())
}
