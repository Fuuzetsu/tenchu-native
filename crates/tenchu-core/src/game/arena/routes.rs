//! Optional arena layouts over retail collision terrain, using its scalar probes.
use super::*;
use crate::{Result, terrain};
use std::collections::{BTreeMap, VecDeque};
use tenchu_assets::terrain::AreaMap;

const GRID: i32 = 1000;

pub(super) struct Layout {
    pub routes: [Vec<Position>; 2],
    pub spawns: Vec<Position>,
    pub bases: [Position; 2],
    nodes: Vec<Position>,
    edges: Vec<Vec<usize>>,
}

pub(super) fn ground(map: &AreaMap, mut p: Position) -> Result<Option<Position>> {
    let mut cursor = terrain::Cursor::new(map);
    let y = terrain::level(map, &mut cursor, Position::new(p.x, p.y - 600, p.z), 0)?;
    if y == terrain::NONE || (y - p.y).abs() > 600 {
        return Ok(None);
    }
    p.y = y;
    let probe = terrain::vector(map, &mut cursor, p, 400, 0)?;
    if probe.attribute & 0x204 != 0 || probe.vector != 0 {
        return Ok(None);
    }
    // Check headroom as well: a valid floor alone can lie inside a wall or below a roof.
    let head = terrain::level(map, &mut cursor, Position::new(p.x, p.y - 1700, p.z), 0)?;
    Ok((head == y).then_some(p))
}

pub(super) fn segment(map: &AreaMap, a: Position, b: Position) -> Result<bool> {
    let steps = ((a.x - b.x).abs().max((a.z - b.z).abs()) / 200).max(1);
    for i in 0..=steps {
        let p = Position::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * i / steps);
        let Some(floor) = ground(map, p)? else {
            return Ok(false);
        };
        if (floor.y - p.y).abs() > 300 {
            return Ok(false);
        }
    }
    Ok(true)
}

// Start with the connected walkable mesh, then refine toward the drop point at
// sub-player scale. Never choose the flag's base as a special fallback.
pub(super) fn nearest_ground(
    map: &AreaMap,
    nodes: &[Position],
    origin: Position,
) -> Result<Position> {
    let distance = |p: Position| {
        (0..3)
            .map(|i| (i64::from(p[i]) - i64::from(origin[i])).pow(2))
            .sum::<i64>()
    };
    let mut best = *nodes
        .iter()
        .min_by_key(|&&p| distance(p))
        .ok_or("Flag recovery needs walkable terrain")?;
    for step in [1000, 500, 250, 100, 25] {
        for _ in 0..16 {
            let previous = best;
            for dx in [-step, 0, step] {
                for dz in [-step, 0, step] {
                    let p = Position::new(previous.x + dx, previous.y, previous.z + dz);
                    if let Some(p) = ground(map, p)?
                        && distance(p) < distance(best)
                        && segment(map, previous, p)?
                    {
                        best = p;
                    }
                }
            }
            if previous == best {
                break;
            }
        }
    }
    Ok(best)
}

impl Layout {
    pub fn build(map: &AreaMap, seeds: &[Position]) -> Result<Self> {
        let bounds = [
            seeds.iter().map(|p| p.x).min().unwrap() - 6000,
            seeds.iter().map(|p| p.z).min().unwrap() - 6000,
            seeds.iter().map(|p| p.x).max().unwrap() + 6000,
            seeds.iter().map(|p| p.z).max().unwrap() + 6000,
        ];
        let mut positions = Vec::new();
        let mut edges: Vec<Vec<usize>> = Vec::new();
        let mut index = BTreeMap::new();
        let insert = |p: Position,
                      positions: &mut Vec<Position>,
                      edges: &mut Vec<Vec<usize>>,
                      index: &mut BTreeMap<[i32; 3], usize>| {
            *index.entry(p.to_array()).or_insert_with(|| {
                let id = positions.len();
                positions.push(p);
                edges.push(Vec::new());
                id
            })
        };
        for &seed in seeds {
            let p = Position::new(
                seed.x.div_euclid(GRID) * GRID,
                seed.y,
                seed.z.div_euclid(GRID) * GRID,
            );
            if let Some(p) = ground(map, p)? {
                insert(p, &mut positions, &mut edges, &mut index);
            }
        }
        let mut at = 0;
        while at < positions.len() {
            let from = positions[at];
            for [dx, dz] in [[-GRID, 0], [GRID, 0], [0, -GRID], [0, GRID]] {
                let next = Position::new(from.x + dx, from.y, from.z + dz);
                if next.x < bounds[0]
                    || next.z < bounds[1]
                    || next.x > bounds[2]
                    || next.z > bounds[3]
                {
                    continue;
                }
                let Some(next) = ground(map, next)? else {
                    continue;
                };
                if !segment(map, from, next)? {
                    continue;
                }
                if positions.len() >= 24000 && !index.contains_key(&next.to_array()) {
                    continue;
                }
                let other = insert(next, &mut positions, &mut edges, &mut index);
                if !edges[at].contains(&other) {
                    edges[at].push(other);
                }
                if !edges[other].contains(&at) {
                    edges[other].push(at);
                }
            }
            at += 1;
        }
        if positions.is_empty() {
            return Err("This stage has no safe arena route".into());
        }
        let mut visited = vec![false; positions.len()];
        let mut component = Vec::new();
        for start in 0..positions.len() {
            if visited[start] {
                continue;
            }
            let (distance, _) = search(&edges, start);
            let members: Vec<_> = distance
                .iter()
                .enumerate()
                .filter(|(_, d)| **d != usize::MAX)
                .map(|(i, _)| {
                    visited[i] = true;
                    i
                })
                .collect();
            if members.len() > component.len() {
                component = members;
            }
        }
        let (distance, _) = search(&edges, component[0]);
        let a = farthest(&component, &distance);
        let (distance, _) = search(&edges, a);
        let b = farthest(&component, &distance);
        let (_, parents) = search(&edges, a);
        let first = path(&positions, &parents, a, b);
        if first.len() < 5 {
            return Err("This stage has no connected arena route of sufficient length".into());
        }
        // A second approach starts farthest from the main route, not just its reverse.
        let c = *component
            .iter()
            .max_by_key(|&&i| {
                first
                    .iter()
                    .map(|&p| super::distance(p, positions[i]))
                    .min()
                    .unwrap()
            })
            .unwrap();
        let (distance, parents) = search(&edges, c);
        let d = farthest(&component, &distance);
        let second = path(&positions, &parents, c, d);
        let base_ids = balanced_bases(map, &positions, &edges, &component)?;
        let bases = base_ids.map(|i| positions[i]);
        let spawns = component.into_iter().map(|i| positions[i]).collect();
        Ok(Self {
            routes: [first, second],
            spawns,
            bases,
            nodes: positions,
            edges,
        })
    }
    pub fn team_spawns(&self, bases: [Position; 2]) -> [Vec<Position>; 2] {
        bases.map(|base| {
            let start = self.nodes.iter().position(|&p| p == base).unwrap();
            let (distance, _) = search(&self.edges, start);
            self.nodes
                .iter()
                .enumerate()
                .filter(|(i, _)| distance[*i] <= 6)
                .map(|(_, &p)| p)
                .collect()
        })
    }
}

fn balanced_bases(
    map: &AreaMap,
    positions: &[Position],
    edges: &[Vec<usize>],
    component: &[usize],
) -> Result<[usize; 2]> {
    for radius in [1500, 1000, 500, 0] {
        let mut levels: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
        for &i in component {
            let p = positions[i];
            let mut clear = true;
            for dx in [-radius, 0, radius] {
                for dz in [-radius, 0, radius] {
                    let probe = Position::new(p.x + dx, p.y, p.z + dz);
                    clear &= ground(map, probe)?.is_some_and(|g| (g.y - p.y).abs() <= 200)
                        && segment(map, p, probe)?;
                }
            }
            if clear {
                levels.entry(p.y.div_euclid(500)).or_default().push(i);
            }
        }
        let Some(candidates) = levels
            .values()
            .max_by_key(|c| c.len())
            .filter(|c| c.len() > 1)
        else {
            continue;
        };
        let (distance, _) = search(edges, candidates[0]);
        let a = farthest(candidates, &distance);
        let (distance, _) = search(edges, a);
        let b = farthest(candidates, &distance);
        if distance[b] >= 6 && super::distance(positions[a], positions[b]) > 4_000_000 {
            return Ok([a, b]);
        }
    }
    Err("Stage has no balanced, connected flag bases".into())
}

fn search(edges: &[Vec<usize>], start: usize) -> (Vec<usize>, Vec<usize>) {
    let mut distance = vec![usize::MAX; edges.len()];
    let mut parent = vec![usize::MAX; edges.len()];
    let mut queue = VecDeque::from([start]);
    distance[start] = 0;
    while let Some(i) = queue.pop_front() {
        for &j in &edges[i] {
            if distance[j] == usize::MAX {
                distance[j] = distance[i] + 1;
                parent[j] = i;
                queue.push_back(j);
            }
        }
    }
    (distance, parent)
}
fn farthest(component: &[usize], distance: &[usize]) -> usize {
    *component.iter().max_by_key(|&&i| distance[i]).unwrap()
}
fn path(positions: &[Position], parents: &[usize], a: usize, mut b: usize) -> Vec<Position> {
    let mut path = vec![positions[b]];
    while b != a {
        b = parents[b];
        path.push(positions[b]);
    }
    path.reverse();
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires TENCHU_DISC; both objective routes must stay on safe traversable terrain in all stages"]
    fn routes_cover_all_stages() {
        for stage in 0..=10 {
            for hero in 0..=1 {
                for variant in 1..=3 {
                    let game = crate::oracle::game_layout(stage, hero, variant);
                    let seeds: Vec<_> = game
                        .roster
                        .order
                        .iter()
                        .map(|&id| game.roster.get(id).position)
                        .collect();
                    let layout = Layout::build(&game.mission.terrain, &seeds)
                        .unwrap_or_else(|e| panic!("stage {stage}: {e}"));
                    eprintln!(
                        "stage {stage}/{hero}/{variant}: {} safe positions, routes {} / {} waypoints",
                        layout.spawns.len(),
                        layout.routes[0].len(),
                        layout.routes[1].len()
                    );
                    assert_ne!(layout.routes[0], layout.routes[1]);
                    for base in layout.bases {
                        assert_eq!(ground(&game.mission.terrain, base).unwrap(), Some(base));
                    }
                    assert!((layout.bases[0].y - layout.bases[1].y).abs() < 500);
                    for route in &layout.routes {
                        assert!(route.len() >= 5);
                        for pair in route.windows(2) {
                            assert!(segment(&game.mission.terrain, pair[0], pair[1]).unwrap());
                        }
                    }
                }
            }
        }
    }
}
