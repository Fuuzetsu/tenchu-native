use super::{Editor, Theme, Tool, building::Stamp};
use tenchu_assets::{
    Result,
    model::{Corner, Face, Geometry},
    trial::{Cell, Mission, Tile},
};

type Color = [u8; 3];

struct Design {
    name: &'static str,
    size: [i16; 2],
    height: u16,
    timber: Color,
    wall: Color,
    window: Color,
    roof: Color,
    trim: Color,
    eave: i16,
    base: i16,
}

// Append only. Projects and clipboard stamps store these tiles immediately
// after the disc theme's original tiles, in this order.
const DESIGNS: [Design; 3] = [
    Design {
        name: "Town house",
        size: [4, 2],
        height: 3,
        timber: [78, 44, 30],
        wall: [166, 118, 76],
        window: [245, 194, 113],
        roof: [67, 76, 85],
        trim: [99, 86, 71],
        eave: 1250,
        base: 500,
    },
    Design {
        name: "Pagoda",
        size: [5, 5],
        height: 3,
        timber: [163, 44, 24],
        wall: [233, 204, 155],
        window: [66, 41, 34],
        roof: [40, 83, 79],
        trim: [201, 145, 63],
        eave: 1500,
        base: 500,
    },
    Design {
        name: "Castle keep",
        size: [6, 5],
        height: 4,
        timber: [52, 45, 43],
        wall: [222, 218, 193],
        window: [35, 33, 39],
        roof: [49, 59, 79],
        trim: [124, 130, 138],
        eave: 1370,
        base: 1500,
    },
];

#[derive(Clone, Copy)]
pub(super) struct Buildings {
    first: u8,
    foundations: [u8; 3],
}

impl Buildings {
    pub fn install(theme: &mut Theme) -> Option<Self> {
        // Tile 63 rotated three times would encode as the empty cell.
        let first = theme.tiles.len();
        if first + DESIGNS.len() > 63 {
            return None;
        }
        let foundation = |height| {
            theme
                .tiles
                .iter()
                .position(|t| !t.is_ornament() && t.flags & 0x3000 == 0 && t.kind() == height)
                .map(|i| i as u8)
        };
        let foundations = [foundation(0)?, foundation(2)?, foundation(4)?];
        for design in &DESIGNS {
            theme.tiles.push(Tile {
                flags: 0x400 | ((design.height + 1) << 4),
                textures: [-1; 10],
                ornament: Some(theme.ornaments.len()),
                name: format!("{} · {} m section", design.name, design.height),
            });
            theme.ornaments.push(vec![design.geometry()]);
        }
        Some(Self {
            first: first as u8,
            foundations,
        })
    }

    pub fn contains(self, ornament: u8) -> bool {
        ornament != 255 && ornament & 63 >= self.first
    }

    pub fn validate(self, theme: &Theme, mission: &Mission) -> Result<()> {
        let building = |cell: &Cell| self.contains(cell.ornament);
        if mission
            .map
            .iter()
            .any(|c| building(c) && !theme.tile(c.ground).is_some_and(Tile::supports_actor))
            || mission
                .placements
                .iter()
                .any(|p| mission.cell(p.point.x, p.point.z).is_some_and(building))
        {
            return Err("Buildings need level ground without characters.".into());
        }
        Ok(())
    }

    pub fn stamp(self, theme: usize, index: usize) -> Stamp {
        let design = &DESIGNS[index];
        let [width, height] = design.size;
        let mut cells = Vec::new();
        for z in 0..height {
            for x in 0..width {
                let tier = x.min(width - 1 - x).min(z).min(height - 1 - z);
                cells.push(Cell {
                    ground: self.foundations[tier as usize],
                    ornament: self.first + index as u8,
                });
            }
        }
        Stamp {
            name: design.name.into(),
            theme,
            width,
            height,
            cells,
        }
    }
}

impl Editor {
    pub(super) fn building_palette(&mut self, ui: &mut egui::Ui) {
        let Some(buildings) = self.buildings else {
            return;
        };
        ui.collapsing("Buildings", |ui| {
            ui.small("Choose a stamp, then click to replace both terrain layers. R rotates. Roofs are solid.");
            for (index, design) in DESIGNS.iter().enumerate() {
                let [w, h] = design.size;
                let top = design.height + 2 * ((w.min(h) - 1) / 2) as u16;
                let label = format!("{} · {w}×{h} · {top} m", design.name);
                if ui
                    .add_sized([ui.available_width(), 28.0], egui::Button::new(label))
                    .clicked()
                {
                    self.clipboard = Some(buildings.stamp(self.project.mission.theme, index));
                    self.tool = Tool::Stamp;
                    self.notice = format!(
                        "{} · {} ornament slots · R rotates · Esc cancels",
                        design.name, w * h
                    );
                }
            }
            ui.small("Paint individual sections under Ornaments / traps. Save buildings as a .tenchu project.");
        });
    }
}

fn quad(mesh: &mut Geometry, points: [[i16; 3]; 4], color: Color) {
    let start = mesh.vertices.len() as u16;
    mesh.vertices.extend(points);
    mesh.faces.push(Face {
        mode: 0x28,
        flags: 1,
        corners: (start..start + 4)
            .map(|vertex| Corner {
                vertex,
                normal: None,
                color,
                uv: [0, 0],
            })
            .collect(),
        texture: None,
        double_sided: true,
        translucent: false,
    });
}

impl Design {
    fn geometry(&self) -> Geometry {
        let mut mesh = Geometry {
            vertices: vec![],
            joints: vec![],
            normals: vec![],
            faces: vec![],
        };
        let top = -(self.height as i16) * 1000;
        // Each section meets its neighbours at the exact collision height.
        // The eaves slope down outside the roof, leaving the whole top usable.
        for x in (-1000..1000).step_by(250) {
            for (a, b, color) in [
                (x, x + 65, self.roof.map(|c| c + 14)),
                (x + 65, x + 250, self.roof),
            ] {
                quad(
                    &mut mesh,
                    [
                        [a, top, -1000],
                        [b, top, -1000],
                        [a, top, 1000],
                        [b, top, 1000],
                    ],
                    color,
                );
            }
        }
        for (dx, dz) in [(0i16, 1i16), (1, 0), (0, -1), (-1, 0)] {
            let point = |x: i16, y: i16, depth: i16| [x * dz + depth * dx, y, depth * dz - x * dx];
            let shade = |color: Color| {
                if dz == 0 {
                    color.map(|c| c - c / 5)
                } else {
                    color
                }
            };
            let mut panel = |left, right, upper, lower, depth, color| {
                quad(
                    &mut mesh,
                    [
                        point(left, upper, depth),
                        point(right, upper, depth),
                        point(left, lower, depth),
                        point(right, lower, depth),
                    ],
                    shade(color),
                );
            };
            panel(-1000, 1000, top, 0, 1000, self.wall);
            panel(-1000, 1000, -self.base, 0, 1010, [52, 49, 44]);
            for row in 0..self.base / 500 {
                let y = -self.base + row * 500;
                let start = -1000 - (row % 2) * 500;
                for x in (start..1000).step_by(1000) {
                    let tone = 82 + (x / 100 + row * 5).rem_euclid(23) as u8;
                    panel(
                        x.max(-1000),
                        (x + 980).min(1000),
                        y,
                        y + 475,
                        1020,
                        [tone, tone - 4, tone - 8],
                    );
                }
            }
            panel(-650, 650, top + 820, top + 1730, 1010, self.window);
            for x in [-950, 950] {
                panel(x - 50, x + 50, top + 300, -self.base, 1030, self.timber);
                panel(x - 50, x + 50, top + 470, top + 650, 1060, self.trim);
            }
            for x in [-650, -325, 0, 325, 650] {
                panel(x - 30, x + 30, top + 820, top + 1730, 1020, self.timber);
            }
            for y in [
                top + 390,
                top + 720,
                top + 1220,
                top + 1690,
                -self.base - 50,
            ] {
                panel(-1000, 1000, y, y + 105, 1040, self.timber);
            }
            for (y, depth, next_y, next_depth, color) in [
                (top, 1000, top + 310, self.eave, self.roof),
                (top + 310, self.eave, top + 375, self.eave, self.trim),
                (top + 375, self.eave, top + 460, 1000, self.timber),
            ] {
                quad(
                    &mut mesh,
                    [
                        point(-depth, y, depth),
                        point(depth, y, depth),
                        point(-next_depth, next_y, next_depth),
                        point(next_depth, next_y, next_depth),
                    ],
                    shade(color),
                );
            }
        }
        mesh
    }
}
