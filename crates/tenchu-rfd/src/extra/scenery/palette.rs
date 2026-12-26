//! Native disc materials for construction review. UV rectangles select atlas panels.
use tenchu_assets::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Material {
    Autumn,
    Bamboo,
    Bark,
    Blossom,
    BlossomGround,
    Brick,
    Cloth,
    DryGrass,
    Foliage,
    Gold,
    Grass,
    Gravel,
    Hidden,
    Lattice,
    Lava,
    Metal,
    Moss,
    Paper,
    Paving,
    Plaster,
    Reeds,
    Rock,
    Roof,
    Rope,
    Sky,
    Snow,
    Soil,
    Statue,
    Stone,
    Tatami,
    Thatch,
    Water,
    Waterfall,
    Wood,
}

impl Material {
    pub fn parse(name: &str) -> Result<Self> {
        Ok(match name {
            "autumn" => Self::Autumn,
            "bamboo" => Self::Bamboo,
            "bark" => Self::Bark,
            "blossom" => Self::Blossom,
            "blossom_ground" => Self::BlossomGround,
            "brick" => Self::Brick,
            "cloth" => Self::Cloth,
            "dry_grass" => Self::DryGrass,
            "foliage" => Self::Foliage,
            "gold" => Self::Gold,
            "grass" => Self::Grass,
            "gravel" => Self::Gravel,
            "hidden" => Self::Hidden,
            "lattice" => Self::Lattice,
            "lava" => Self::Lava,
            "metal" => Self::Metal,
            "moss" => Self::Moss,
            "paper" => Self::Paper,
            "paving" => Self::Paving,
            "plaster" => Self::Plaster,
            "reeds" => Self::Reeds,
            "rock" => Self::Rock,
            "roof" => Self::Roof,
            "rope" => Self::Rope,
            "sky" => Self::Sky,
            "snow" => Self::Snow,
            "soil" => Self::Soil,
            "statue" => Self::Statue,
            "stone" => Self::Stone,
            "tatami" => Self::Tatami,
            "thatch" => Self::Thatch,
            "water" => Self::Water,
            "waterfall" => Self::Waterfall,
            "wood" => Self::Wood,
            _ => return Err("Unknown RFD remake material".into()),
        })
    }

    pub fn path(self) -> &'static str {
        match self {
            Self::Autumn => "st06_a08_a12.con/z_kareha1.dds",
            Self::Bamboo => "mapobj01.con/c_obj.dds",
            Self::Bark => "st00_a00.con/miki2.dds",
            Self::Blossom => "st03_a00.con/sakura01.dds",
            Self::BlossomGround => "st03_a06.con/etigo_sakura02.dds",
            Self::Brick => "st17_a00_a01_a05.con/renga_a.dds",
            Self::Cloth => "st03_a08.con/tanmono.dds",
            Self::DryGrass => "st14.con/susuki02.dds",
            Self::Foliage => "st00_a00.con/zhappa4.dds",
            Self::Gold => "st02_a11_2.con/gokin.dds",
            Self::Grass => "st00_a00.con/tochi42.dds",
            Self::Gravel => "st01_a13.con/jari.dds",
            Self::Hidden => "st03_a14.con/kuro.dds",
            Self::Lattice => "st00_a00.con/zkousi.dds",
            Self::Lava => "st07_a03.con/ayougan1.dds",
            Self::Metal => "st07_a13.con/3iron_c04.dds",
            Self::Moss => "st06_a00.con/0kokeiw.dds",
            Self::Paper => "st00_a00.con/shouji.dds",
            Self::Paving => "st00_a00.con/mizo.dds",
            Self::Plaster => "st00_a00.con/tutikabe.dds",
            Self::Reeds => "st14.con/zsusuki01.dds",
            Self::Rock => "st00_a00.con/gake23.dds",
            Self::Roof => "st00_a00.con/kawara.dds",
            Self::Rope => "st03_a12.con/nawa.dds",
            Self::Sky => "st17_riki.con/stsora.dds",
            Self::Snow => "st01_a03.con/t4.dds",
            Self::Soil => "st00_a00.con/tochi1.dds",
            Self::Statue => "st00_a00.con/gake23.dds",
            Self::Stone => "st00_a00.con/jouhek34.dds",
            Self::Tatami => "st29_a01.con/1_tatami.dds",
            Self::Thatch => "st05_a02.con/y_wara_yane.dds",
            Self::Water => "st00_a00.con/st00suimen.dds",
            Self::Waterfall => "st26_riki.con/taki.dds",
            Self::Wood => "st00_a00.con/ita.dds",
        }
    }

    pub fn cutout(self) -> bool {
        matches!(
            self,
            Self::Autumn
                | Self::Blossom
                | Self::Foliage
                | Self::Lattice
                | Self::Reeds
                | Self::Thatch
        )
    }

    pub fn uv(self, uv: [f32; 2]) -> [f32; 2] {
        let bounds = match self {
            Self::Bamboo => [0., 0.75, 0.25, 1.],
            Self::Gravel => [0.01, 0.01, 0.49, 0.49],
            Self::Lattice => [0.76, 0., 1., 1.],
            Self::Paper => [0.004, 0.004, 0.23, 0.49],
            Self::Paving => [0.34, 0.01, 0.99, 0.99],
            Self::Plaster => [0.004, 0.008, 0.996, 0.48],
            Self::Roof => [0.002, 0.004, 0.496, 0.996],
            Self::Waterfall => [0., 0., 0.31, 1.],
            Self::Wood => [0.01, 0.01, 0.49, 0.99],
            _ => [0., 0., 1., 1.],
        };
        std::array::from_fn(|axis| bounds[axis] + uv[axis] * (bounds[axis + 2] - bounds[axis]))
    }
}
