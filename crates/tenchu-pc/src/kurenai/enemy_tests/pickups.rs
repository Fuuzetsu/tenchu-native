use super::*;
use tenchu_kurenai::items::Rack;

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_enemy_pickup_alerts() -> tenchu_assets::Result<()> {
    let path = std::env::var_os("TENCHU_KURENAI_DISC").unwrap();
    let assets = Assets::open(crate::source::open_disc(path.as_ref())?)?;
    let stage = assets.stage(0)?;
    let mut data = Resources::load(&assets, Hero::Ayame)?;
    // The first three JP placements are medicine, packaged medicine, and
    // a smoke bomb. Only the unpackaged items affect a guard's next action.
    for (selector, index, behavior, exempt, precaution, retry_medicine) in [
        (24, 0, 1, false, 1, true),
        (24, 1, 1, false, 1, false),
        (24, 2, 1, false, 10, false),
        (24, 2, 8, false, 10, false),
        (24, 2, 1, true, 1, false),
        (32, 2, 1, false, 1, false),
        (33, 0, 1, false, 1, false),
    ] {
        let (mut p, mut m, mut roster) =
            attacking_guard(&assets, &stage, &mut data, selector, 5, 250.);
        m.enemy_control = 1;
        let map = assets.item_map(0, 0)?;
        let pos = map.records[index].position;
        m.items.start_placements(map, &Rack::from_save([-1; 100]))?;
        let e = roster.get_mut(1).unwrap();
        let c = &mut e.unit.actor;
        c.behavior_state = behavior;
        c.behavior_step = 4;
        c.item_evasion_cooldown = 23;
        c.chase_exempt = exempt;
        c.flags &= !0x8000;
        c.action_flags2 |= 0x80000000000;
        c.position = glam::Vec3::from_array(pos);
        c.previous_stage_position = c.position;
        c.stage_position = c.position;
        e.unit.model.set_position(c.position);
        c.update_contact(&mut m.combat, false);

        let code = [10001, 10063, 10019][index];
        let pickup = index + 29;
        for tick in 0..=pickup {
            m.combat.contacts(0);
            roster.tick_enemy(1, &data, &stage, &mut p, &mut m, &mut || 0)?;
            m.tick_items_with_roster(&stage, &data, &mut p, Some(&mut roster), &mut || 0)?;
            if tick < pickup {
                let c = &roster.get(1).unwrap().unit.actor;
                assert_eq!(c.inventory.count(code), 0);
                assert_ne!(c.action_flags2 & 0x80000000000, 0);
                assert_eq!(m.master.precaution, 1);
            }
        }
        let c = &roster.get(1).unwrap().unit.actor;
        assert_eq!((c.action, c.step, c.inventory.count(code)), (0x62, 2, 1));
        assert_eq!(c.action_flags2 & 0x80000000000 == 0, retry_medicine);
        assert!(m.selection.acquired.is_empty());
        assert_eq!(m.master.precaution, precaution);
        if precaution == 10 {
            assert_eq!(m.master.sender, Some(c.id));
            assert_eq!(m.pending_precaution, 10);
            assert_eq!(m.master.frames, data.timing[1].alert[0]);
        }
        let next = if precaution == 10 && behavior == 1 {
            (10, 0, 0)
        } else {
            (behavior, 4, 23)
        };
        assert_eq!(
            (c.behavior_state, c.behavior_step, c.item_evasion_cooldown),
            next
        );
    }
    Ok(())
}
