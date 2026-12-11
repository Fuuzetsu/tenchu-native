use super::*;
use std::collections::BTreeMap;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(in crate::tenchu2::native) struct Injury {
    pub index: usize,
    pub matrix: Matrix,
}

pub(in crate::tenchu2::native) struct Carried {
    name: String,
    position: tenchu_core::math::Position,
    injury: Injury,
}

fn identity(name: &str) -> &str {
    match tenchu_assets::tenchu2::characters::hero(name) {
        Some(0) => "rikimaru",
        Some(1) => "ayame",
        Some(2) => "tatumaru",
        _ => name,
    }
}

pub(in crate::tenchu2::native) fn gameplay(
    session: &super::super::Session,
) -> Result<Vec<Carried>> {
    let world = &session.world;
    let mut scene = world.scene.clone();
    let mut carried = Vec::new();
    for (owner, (agent, instance)) in world.actors.iter().zip(&world.instances).enumerate() {
        let actor = &agent.actor;
        let Some(part) = actor.severed() else {
            continue;
        };
        let definition = session
            .assets
            .resources
            .registry
            .actor(actor.definition_kind())
            .ok_or("Missing injured actor definition")?;
        carried.push(Carried {
            name: if owner == world.player {
                ["rikimaru", "ayame", "tatumaru"][session.assets.hero].into()
            } else {
                identity(&definition.model).into()
            },
            position: actor.position,
            injury: Injury {
                index: part.index,
                matrix: scene.world(instance.rig.joints[part.index])?,
            },
        });
    }
    Ok(carried)
}

impl Story {
    pub(in crate::tenchu2::native) fn carry_injuries(&self) -> Result<Vec<Carried>> {
        self.injuries
            .iter()
            .map(|(&slot, injury)| {
                let model = &self.resources.models[&self.resources.script.actors[slot].model];
                let pose = self.state.actors[slot].pose(&model.parts)?;
                Ok(Carried {
                    name: identity(&model.name).into(),
                    position: pose.translation[0],
                    injury: injury.clone(),
                })
            })
            .collect()
    }

    pub(in crate::tenchu2::native) fn inherit_injuries(
        &mut self,
        carried: Vec<Carried>,
    ) -> Result<()> {
        let mut injuries = BTreeMap::new();
        for carried in carried {
            let mut nearest = None;
            for (slot, animation) in self.resources.script.actors.iter().enumerate() {
                let Some(model) = self.resources.models.get(&animation.model) else {
                    continue;
                };
                if identity(&model.name) != carried.name
                    || injuries.contains_key(&slot)
                    || carried.injury.index >= model.parts.len()
                {
                    continue;
                }
                let position = self.state.actors[slot].pose(&model.parts)?.translation[0];
                let distance: i64 = position
                    .to_array()
                    .into_iter()
                    .zip(carried.position.to_array())
                    .map(|(a, b)| (i64::from(a) - i64::from(b)).pow(2))
                    .sum();
                if nearest.is_none_or(|(_, old)| distance < old) {
                    nearest = Some((slot, distance));
                }
            }
            if let Some((slot, _)) = nearest {
                injuries.insert(slot, carried.injury);
            }
        }
        self.injuries = injuries;
        Ok(())
    }

    pub(in crate::tenchu2::native) fn attached_injury(
        &self,
        slot: usize,
    ) -> Result<Option<(usize, Matrix)>> {
        let Some(injury) = self.injuries.get(&slot) else {
            return Ok(None);
        };
        let model = &self.resources.models[&self.resources.script.actors[slot].model];
        let pose = self.state.actors[slot].pose(&model.parts)?;
        Ok(Some((
            injury.index,
            pose.matrices(&self.math, Matrix::default())[injury.index],
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires Japanese TENCHU2_DISC; severed head/arms survive story transitions and saved playback for all heroes"]
    fn native_story_keeps_dismemberment_and_retail_motion() {
        let disc =
            crate::source::open_disc(std::env::var_os("TENCHU2_DISC").unwrap().as_ref()).unwrap();
        let campaign = tenchu_assets::tenchu2::campaign::Campaign::load(&disc).unwrap();
        for hero in 0..3 {
            let (sequence, event) = campaign
                .sequences
                .iter()
                .enumerate()
                .filter(|(_, row)| row.kind == tenchu_assets::tenchu2::campaign::Kind::Event)
                .find_map(|(sequence, row)| {
                    let story = Story::load(&disc, sequence, row.resource, 17).ok()?;
                    story
                        .resources
                        .models
                        .values()
                        .any(|model| model.name == ["rikimaru", "ayame", "tatumaru"][hero])
                        .then_some((sequence, row.resource))
                })
                .expect("hero cutscene");
            for (head, side) in [(100, 100), (0, 100), (0, 0)] {
                let (mut session, _) = crate::tenchu2::native::dismemberment_tests::fixture(hero);
                let player = session.world.player;
                crate::tenchu2::native::dismemberment_tests::death(
                    &mut session,
                    player,
                    head,
                    side,
                );
                for _ in 0..10 {
                    session.step(0).unwrap();
                }
                let index = session.world.actors[player]
                    .actor
                    .severed()
                    .expect("detached")
                    .index;
                let mut story = Story::load(&disc, sequence, event, 17).unwrap();
                story.step(true).unwrap();
                let original = serde_json::to_vec(&story.state).unwrap();
                story.inherit_injuries(gameplay(&session).unwrap()).unwrap();
                assert_eq!(serde_json::to_vec(&story.state).unwrap(), original);
                assert_eq!(
                    story.injuries.len(),
                    1,
                    "hero {hero} event {event} models {:?}",
                    story
                        .resources
                        .models
                        .values()
                        .map(|m| &m.name)
                        .collect::<Vec<_>>()
                );
                let (&slot, injury) = story.injuries.iter().next().unwrap();
                assert_eq!(injury.index, index);
                let detached = injury.matrix;
                for _ in 0..100 {
                    story.step(true).unwrap();
                    assert_eq!(story.matrices(slot).unwrap().unwrap()[index], detached);
                }
                let saved = story.capture_state().unwrap();
                let mut restored = Story::load(&disc, sequence, event, 1).unwrap();
                assert!(restored.injuries.is_empty());
                restored.restore_state(&disc, &saved).unwrap();
                assert_eq!(
                    restored.matrices(slot).unwrap(),
                    story.matrices(slot).unwrap()
                );
                let mut next = Story::load(&disc, sequence, event, 17).unwrap();
                next.step(true).unwrap();
                next.inherit_injuries(story.carry_injuries().unwrap())
                    .unwrap();
                assert_eq!(next.matrices(slot).unwrap().unwrap()[index], detached);
            }
        }
    }
}
