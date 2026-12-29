use super::{Vec3, assets};
use tenchu_kurenai::{
    messages,
    particles::{Animation, Task},
    save::Save,
    world::{Playhouse, World},
};

fn layer(world: &World, kind: u16) -> Option<&Animation> {
    world.mission.particles.tasks.iter().find_map(|t| match t {
        Task::Animation(a) if a.kind == kind => Some(a.as_ref()),
        _ => None,
    })
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_anchors() {
    let data = assets();
    let mut p = Playhouse::load(&data, &Save::default(), 3, 0, Default::default()).unwrap();
    let mut frames = 0;
    for _ in 0..3500 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        if let Some(a) = layer(w, 245) {
            frames += 1;
            if frames == 3 {
                assert_eq!(a.particles.len(), 12);
                assert_eq!(a.position, w.player.model.bone_position(9));
                assert_eq!(a.particles[1].life, 79);
            }
        }
    }
    // The first delayed restart refreshes maxDuration. At phase 120
    // the third slot has already expired and selects the zero recipe.
    assert_eq!(frames, 122);

    let mut p = Playhouse::load(&data, &Save::default(), 25, 0, Default::default()).unwrap();
    let mut frames = 0;
    for _ in 0..6500 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        if let Some(a) = layer(w, 237) {
            frames += 1;
            if frames == 2 {
                assert_eq!(a.particles.len(), 16);
                let member = &w.story.as_ref().unwrap().cast.members[3];
                assert_eq!(member.resource, 14);
                assert_eq!(a.position, member.model.bone_position(18));
            }
        }
    }
    // The repeating effect survives clip changes until Hitoha's end command.
    assert_eq!(frames, 691);
    assert!(layer(&p.world, 237).is_none());
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_drift() {
    let data = assets();
    let mut p = Playhouse::load(&data, &Save::default(), 26, 0, Default::default()).unwrap();
    let mut at = None;
    let mut life = 0;
    let mut frames = 0;
    for _ in 0..9700 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        if let Some(a) = layer(w, 219) {
            frames += 1;
            assert_eq!(a.position, Vec3::new(4060., -2101., -10194.));
            match frames {
                1 => {
                    assert_eq!(w.mission.particles.tasks.len(), 8);
                    at = Some(layer(w, 251).unwrap().position);
                }
                3 => {
                    let velocity = Vec3::new(-0.4, 0., 1.1) * 0.9966;
                    assert_eq!(layer(w, 251).unwrap().position, at.unwrap() + velocity);
                    assert_eq!(layer(w, 247).unwrap().position, at.unwrap());
                    life = a.particles[0].life;
                }
                591 => assert_eq!(a.particles[0].life, life),
                592 => assert_eq!(a.particles[0].life, life - 1),
                _ => (),
            }
        } else if frames != 0 {
            break;
        }
    }
    assert_eq!(frames, 790);
}

#[test]
#[ignore = "requires TENCHU_KURENAI_DISC, Japanese SLPS-25384"]
fn kurenai_disc_scene_screen() {
    let data = assets();
    let mut p = Playhouse::load(&data, &Save::default(), 38, 0, Default::default()).unwrap();
    let msg = data.messages(16).unwrap();
    let mut frames = 0;
    let mut peak = 0;
    for _ in 0..7000 {
        if p.tick(&data, &Default::default(), &mut || 7).unwrap() {
            break;
        }
        let w = &p.world;
        if layer(w, 5).is_some() {
            frames += 1;
            if frames == 2 {
                assert_eq!(w.mission.particles.tasks.len(), 9);
                assert_eq!(layer(w, 11).unwrap().particles.len(), 16);
            }
            let quads = messages::prompts(w, &msg);
            let screen = quads.iter().filter(|q| q.page == 4).count();
            peak = peak.max(screen);
            assert!(
                quads
                    .iter()
                    .all(|q| q.xy.iter().flatten().all(|v| v.is_finite()))
            );
        } else if frames != 0 {
            break;
        }
    }
    assert!(frames > 125);
    assert!(peak > 40);
}
