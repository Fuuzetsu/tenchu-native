use std::collections::BTreeSet;
use tenchu_assets::{
    ReadAt, Result,
    disc::Disc,
    game::{GameAssets, Stage},
    script::{Command, Language, Scripts},
    stage::Layout,
    tenchu2::{self, campaign::Campaign},
};

pub struct GaisenStage {
    pub stage: Stage,
    pub layouts: [Layout; 3],
    /// Rikimaru and Ayame's CAD sequence IDs, including failure scenes.
    pub scenes: [Vec<i16>; 2],
}

pub fn gaisen(game: &GameAssets<impl ReadAt>) -> Result<Vec<GaisenStage>> {
    let mut stages = game.stages()?;
    stages.sort_by_key(|stage| (stage.order, stage.id));
    stages
        .into_iter()
        .map(|stage| {
            let layouts = [
                Layout::load(game, &stage, 1)?,
                Layout::load(game, &stage, 2)?,
                Layout::load(game, &stage, 3)?,
            ];
            let mut scenes = [Vec::new(), Vec::new()];
            for (hero, scenes) in scenes.iter_mut().enumerate() {
                let scripts = Scripts::load(game, stage.id, hero as i16, Language::English)?;
                for command in scripts.cutscenes.commands {
                    if let Command::Sequence { id, .. } = command
                        && !scenes.contains(&id)
                    {
                        scenes.push(id);
                    }
                }
            }
            Ok(GaisenStage {
                stage,
                layouts,
                scenes,
            })
        })
        .collect()
}

pub struct Mission {
    pub hero: usize,
    pub slot: usize,
    pub start: usize,
    /// Success and failure branches, including endings after the results screen.
    /// These are source IDs, not a replacement for the graph's next/failure edges.
    pub sequences: Vec<usize>,
}

pub struct Tenchu2 {
    pub campaign: Campaign,
    pub missions: Vec<Mission>,
    /// Retain unused source rows for auditing without adding them to a story route.
    pub unassigned_sequences: Vec<usize>,
    /// Every authored gameplay layout, including any not reached by the campaign.
    pub layouts: Vec<tenchu2::layout::Layout>,
    /// Includes maps used only in scenes, rather than just the gameplay maps.
    pub maps: Vec<usize>,
}

impl Tenchu2 {
    /// The full campaign graph currently requires the supported Japanese disc.
    pub fn load(disc: &Disc<impl ReadAt>) -> Result<Self> {
        let campaign = Campaign::load(disc)?;
        let missions = missions(&campaign)?;
        let reached: BTreeSet<_> = missions
            .iter()
            .flat_map(|mission| mission.sequences.iter().copied())
            .collect();
        let unassigned_sequences = (0..campaign.sequences.len())
            .filter(|id| !reached.contains(id))
            .collect();
        let layouts = tenchu2::layout::Layout::available(disc)?;
        let maps = tenchu2::level::Level::available(disc)?;
        for layout in &layouts {
            let row = campaign
                .sequences
                .get(layout.sequence)
                .ok_or("Tenchu 2 layout has no sequence record")?;
            if !matches!(row.kind, tenchu2::campaign::Kind::Gameplay(_))
                || usize::from(row.resource) != layout.map
                || !maps.contains(&layout.map)
            {
                return Err(format!(
                    "Tenchu 2 layout {} does not match its source map",
                    layout.sequence
                ));
            }
        }
        for mission in &missions {
            for &id in &mission.sequences {
                if matches!(
                    campaign.sequences[id].kind,
                    tenchu2::campaign::Kind::Gameplay(_)
                ) && !layouts.iter().any(|layout| layout.sequence == id)
                {
                    return Err(format!("Missing Tenchu 2 gameplay layout {id}"));
                }
            }
        }
        Ok(Self {
            campaign,
            missions,
            unassigned_sequences,
            layouts,
            maps,
        })
    }
}

fn missions(campaign: &Campaign) -> Result<Vec<Mission>> {
    let starts: BTreeSet<_> = campaign
        .starts
        .iter()
        .flatten()
        .flatten()
        .copied()
        .collect();
    let mut missions = Vec::new();
    for (hero, row) in campaign.starts.iter().enumerate() {
        for (slot, &start) in row.iter().enumerate() {
            let Some(start) = start else { continue };
            let mut sequences = Vec::new();
            let mut visited = BTreeSet::new();
            let mut pending = vec![start];
            while let Some(id) = pending.pop() {
                if (id != start && starts.contains(&id)) || !visited.insert(id) {
                    continue;
                }
                let sequence = campaign
                    .sequences
                    .get(id)
                    .ok_or("Tenchu 2 mission link is outside the sequence table")?;
                sequences.push(id);
                pending.extend(sequence.failure);
                pending.extend(sequence.next);
            }
            missions.push(Mission {
                hero,
                slot,
                start,
                sequences,
            });
        }
    }
    Ok(missions)
}

#[cfg(test)]
mod tests;
