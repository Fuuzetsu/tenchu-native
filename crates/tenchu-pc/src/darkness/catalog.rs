pub(super) mod ps2;

// S4 package stems are stable across the model picker and the moveset selector.
pub fn name(id: &str) -> String {
    let (base, variant) = id.split_once("-tex").unwrap_or((id, ""));
    let name = match base {
        "pl00" => "Rikimaru",
        "pl01" => "Ayame",
        "pl02" => "Tesshu",
        "pl10" => "Rikimaru · alternate",
        "pl11" => "Ayame · alternate",
        "pl12" => "Tesshu · alternate",
        "pl20" => "Rikimaru · double",
        "bs00" => "Tenrai",
        "bs01" => "Tatsumaru",
        "bs02" => "Onikage",
        "bs03" => "Armoured swordsman",
        "bs04" => "Chimera",
        "bs05" => "Jinnai",
        "bs06" => "Kagura",
        "bs08" => "Nasu",
        "bs09" => "Echigoya",
        "bs10" => "Hamada",
        "bs11" => "Brothers",
        "bs12" => "Hyakubake",
        "bs13" => "Kyonin",
        "bs16" => "Tenrai · alternate",
        "bs17" => "Tenrai · transformed",
        "bs18" => "Nakamura",
        "bs19" => "Doctor · BS19",
        "bs20" => "Onikage · alternate",
        "bs21" => "Mifuyu",
        "bs22" => "Yuge",
        "em00" => "Samurai",
        "em01" => "Ronin",
        "em02" => "Guard",
        "em03" => "Kunoichi",
        "em04" => "Ninja",
        "em05" => "Skeletal warrior",
        "em06" => "Severed head · masked",
        "em07" => "Demon",
        "em08" => "Animated armour",
        "em09" => "Paper spirit",
        "em10" => "Monk warrior",
        "em11" => "Straw-hatted monk",
        "em12" => "Hound",
        "em13" => "Wolf",
        "em14" => "Ninja hound",
        "em15" => "Pale hound",
        "em16" => "Black kunoichi",
        "em17" => "White demon",
        "em18" => "Skeletal warrior · alternate",
        "em19" => "Severed head",
        "em20" => "Severed head · mask",
        "em21" => "Severed head · hair",
        "em22" => "Bear",
        "em23" => "Straw-hatted monk · alternate",
        "em24" => "Guard · EM24",
        "em25" => "Guard · EM25",
        "em26" => "Spirit · costume part",
        "em27" => "Ninja · EM27",
        "em28" => "Kunoichi · EM28",
        "em29" => "Samurai · EM29",
        "em30" => "Samurai · EM30",
        "npc00" => "Lord Gohda",
        "npc01" => "Sekiya",
        "npc02" => "Princess Kiku",
        "npc03" => "Villager · NPC03",
        "npc04" => "Villager · NPC04",
        "npc05" => "Young villager",
        "npc06" => "Merchant",
        "npc07" => "Dog",
        "npc08" => "Villager · NPC08",
        "npc0900" => "Ginger cat",
        "npc0901" => "Calico cat",
        "npc0902" => "Tabby cat",
        "npc10" => "Frog",
        "npc11" => "Mouse",
        "npc13" => "Blue-haired woman",
        "npc14" => "Crow",
        "npc15" => "Moth",
        "npc16" => "Beetle",
        "npc17" => "Heron",
        "npc18" => "Villager · NPC18",
        "s4tr00h" => "Branch · scenery",
        "s4tr01h" => "Bush · scenery",
        "s5tr00h" => "Tree · scenery",
        "s5tr01h" => "Tree · scenery alternate",
        _ => base,
    };
    if variant.is_empty() {
        name.to_owned()
    } else {
        format!("{name} · outfit {variant}")
    }
}

pub fn humanoid(id: &str) -> bool {
    let base = id.split('-').next().unwrap();
    !matches!(
        base,
        "em06"
            | "em12"
            | "em13"
            | "em14"
            | "em15"
            | "em19"
            | "em20"
            | "em21"
            | "em22"
            | "em26"
            | "npc07"
            | "npc0900"
            | "npc0901"
            | "npc0902"
            | "npc10"
            | "npc11"
            | "npc14"
            | "npc15"
            | "npc16"
            | "npc17"
    ) && !base.starts_with('s')
}
