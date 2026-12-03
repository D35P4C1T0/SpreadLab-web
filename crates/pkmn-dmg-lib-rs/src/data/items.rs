use crate::types::{Item, PokemonType};

pub fn item_boost_type(item: Item) -> Option<PokemonType> {
    use Item::*;
    use PokemonType::*;
    match item {
        SilkScarf => Some(Normal),
        BlackBelt | FistPlate => Some(Fighting),
        BlackGlasses | DreadPlate => Some(Dark),
        Charcoal | FlamePlate => Some(Fire),
        DragonFang | DracoPlate => Some(Dragon),
        HardStone | StonePlate => Some(Rock),
        Magnet | ZapPlate => Some(Electric),
        MetalCoat | IronPlate => Some(Steel),
        MiracleSeed | MeadowPlate => Some(Grass),
        MysticWater | SplashPlate => Some(Water),
        NeverMeltIce | IciclePlate => Some(Ice),
        PoisonBarb | ToxicPlate => Some(Poison),
        SharpBeak | SkyPlate => Some(Flying),
        SilverPowder | InsectPlate => Some(Bug),
        SoftSand | EarthPlate => Some(Ground),
        SpellTag | SpookyPlate => Some(Ghost),
        TwistedSpoon | MindPlate => Some(Psychic),
        FairyFeather => Some(Fairy),
        _ => Option::None,
    }
}

pub fn drive_type(item: Item) -> Option<PokemonType> {
    match item {
        Item::BurnDrive => Some(PokemonType::Fire),
        Item::ChillDrive => Some(PokemonType::Ice),
        Item::DouseDrive => Some(PokemonType::Water),
        Item::ShockDrive => Some(PokemonType::Electric),
        _ => Option::None,
    }
}

pub fn memory_type(item: Item) -> Option<PokemonType> {
    use Item::*;
    use PokemonType::*;
    match item {
        BugMemory => Some(Bug),
        DarkMemory => Some(Dark),
        DragonMemory => Some(Dragon),
        ElectricMemory => Some(Electric),
        FairyMemory => Some(Fairy),
        FightingMemory => Some(Fighting),
        FireMemory => Some(Fire),
        FlyingMemory => Some(Flying),
        GhostMemory => Some(Ghost),
        GrassMemory => Some(Grass),
        GroundMemory => Some(Ground),
        IceMemory => Some(Ice),
        PoisonMemory => Some(Poison),
        PsychicMemory => Some(Psychic),
        RockMemory => Some(Rock),
        SteelMemory => Some(Steel),
        WaterMemory => Some(Water),
        _ => Option::None,
    }
}

pub fn gem_type(item: Item) -> Option<PokemonType> {
    use Item::*;
    use PokemonType::*;
    match item {
        NormalGem => Some(Normal),
        FireGem => Some(Fire),
        WaterGem => Some(Water),
        ElectricGem => Some(Electric),
        GrassGem => Some(Grass),
        IceGem => Some(Ice),
        FightingGem => Some(Fighting),
        PoisonGem => Some(Poison),
        GroundGem => Some(Ground),
        FlyingGem => Some(Flying),
        PsychicGem => Some(Psychic),
        BugGem => Some(Bug),
        RockGem => Some(Rock),
        GhostGem => Some(Ghost),
        DragonGem => Some(Dragon),
        DarkGem => Some(Dark),
        SteelGem => Some(Steel),
        FairyGem => Some(Fairy),
        _ => Option::None,
    }
}

pub fn is_gem(item: Item) -> bool {
    matches!(
        item,
        Item::NormalGem
            | Item::FireGem
            | Item::WaterGem
            | Item::ElectricGem
            | Item::GrassGem
            | Item::IceGem
            | Item::FightingGem
            | Item::PoisonGem
            | Item::GroundGem
            | Item::FlyingGem
            | Item::PsychicGem
            | Item::BugGem
            | Item::RockGem
            | Item::GhostGem
            | Item::DragonGem
            | Item::DarkGem
            | Item::SteelGem
            | Item::FairyGem
    )
}

pub fn berry_resist_type(item: Item) -> Option<PokemonType> {
    use Item::*;
    use PokemonType::*;
    match item {
        ChilanBerry => Some(Normal),
        OccaBerry => Some(Fire),
        PasshoBerry => Some(Water),
        WacanBerry => Some(Electric),
        RindoBerry => Some(Grass),
        YacheBerry => Some(Ice),
        ChopleBerry => Some(Fighting),
        KebiaBerry => Some(Poison),
        ShucaBerry => Some(Ground),
        CobaBerry => Some(Flying),
        PayapaBerry => Some(Psychic),
        TangaBerry => Some(Bug),
        ChartiBerry => Some(Rock),
        KasibBerry => Some(Ghost),
        HabanBerry => Some(Dragon),
        ColburBerry => Some(Dark),
        BabiriBerry => Some(Steel),
        RoseliBerry => Some(Fairy),
        _ => Option::None,
    }
}

pub fn natural_gift(item: Item) -> Option<(PokemonType, u16)> {
    use Item::*;
    use PokemonType::*;
    let gift = match item {
        AguavBerry => (Dragon, 80),
        ApicotBerry => (Ground, 100),
        AspearBerry => (Ice, 80),
        BabiriBerry => (Steel, 80),
        BelueBerry => (Electric, 100),
        BlukBerry => (Fire, 90),
        ChartiBerry => (Rock, 80),
        CheriBerry => (Fire, 80),
        ChestoBerry => (Water, 80),
        ChilanBerry => (Normal, 80),
        ChopleBerry => (Fighting, 80),
        CobaBerry => (Flying, 80),
        ColburBerry => (Dark, 80),
        CornnBerry => (Bug, 90),
        CustapBerry => (Ghost, 100),
        DurinBerry => (Water, 100),
        EnigmaBerry => (Bug, 100),
        FigyBerry => (Bug, 80),
        GanlonBerry => (Ice, 100),
        GrepaBerry => (Flying, 90),
        HabanBerry => (Dragon, 80),
        HondewBerry => (Ground, 90),
        IapapaBerry => (Dark, 80),
        JabocaBerry => (Dragon, 100),
        KasibBerry => (Ghost, 80),
        KebiaBerry => (Poison, 80),
        KeeBerry => (Fairy, 100),
        LansatBerry => (Flying, 100),
        LeppaBerry => (Fighting, 80),
        LiechiBerry => (Grass, 100),
        LumBerry => (Flying, 80),
        MagoBerry => (Ghost, 80),
        MagostBerry => (Rock, 90),
        MarangaBerry => (Dark, 100),
        MicleBerry => (Rock, 100),
        NanabBerry => (Water, 90),
        NomelBerry => (Dragon, 90),
        OccaBerry => (Fire, 80),
        OranBerry => (Poison, 80),
        PamtreBerry => (Steel, 90),
        PasshoBerry => (Water, 80),
        PayapaBerry => (Psychic, 80),
        PechaBerry => (Electric, 80),
        PersimBerry => (Ground, 80),
        PetayaBerry => (Poison, 100),
        PinapBerry => (Grass, 90),
        PomegBerry => (Ice, 90),
        QualotBerry => (Poison, 90),
        RabutaBerry => (Ghost, 90),
        RawstBerry => (Grass, 80),
        RazzBerry => (Steel, 80),
        RindoBerry => (Grass, 80),
        RoseliBerry => (Fairy, 80),
        RowapBerry => (Dark, 100),
        SalacBerry => (Fighting, 100),
        ShucaBerry => (Ground, 80),
        SitrusBerry => (Psychic, 80),
        SpelonBerry => (Dark, 90),
        StarfBerry => (Psychic, 100),
        TamatoBerry => (Psychic, 90),
        TangaBerry => (Bug, 80),
        WacanBerry => (Electric, 80),
        WatmelBerry => (Fire, 100),
        WepearBerry => (Electric, 90),
        WikiBerry => (Rock, 80),
        YacheBerry => (Ice, 80),
        _ => return Option::None,
    };
    Some(gift)
}

pub fn is_berry(item: Item) -> bool {
    natural_gift(item).is_some()
}

pub fn fling_power(item: Item) -> Option<u16> {
    use Item::*;
    let power = match item {
        None => return Option::None,
        IronBall => 130,
        HardStone => 100,
        RockyHelmet | Leek => 60,
        BindingBand | TerrainExtender => 30,
        FlamePlate | SplashPlate | ZapPlate | MeadowPlate | IciclePlate | FistPlate
        | ToxicPlate | EarthPlate | SkyPlate | MindPlate | InsectPlate | StonePlate
        | SpookyPlate | DracoPlate | DreadPlate | IronPlate => 90,
        AssaultVest | WeaknessPolicy => 80,
        PoisonBarb | DragonFang => 70,
        UtilityUmbrella => 60,
        SharpBeak => 50,
        BlackBelt | BlackGlasses | Charcoal | FlameOrb | LifeOrb | LightBall | Magnet
        | MetalCoat | MiracleSeed | MysticWater | NeverMeltIce | SpellTag | ToxicOrb
        | TwistedSpoon | FloatStone | ProtectivePads | PunchingGlove | ShellBell
        | AbilityShield | BoosterEnergy | ClearAmulet | AdrenalineOrb => 30,
        CustomFlingPower(power) => power,
        _ => 10,
    };
    Some(power)
}

pub fn can_fling(item: Item, attacker_name: &str, defender_ability: crate::types::Ability) -> bool {
    use crate::types::Ability;
    if matches!(item, Item::None | Item::KlutzSuppressed) || is_gem(item) {
        return false;
    }
    if matches!(defender_ability, Ability::AsOne | Ability::Unnerve) && is_berry(item) {
        return false;
    }
    if attacker_name == "Arceus" && item_boost_type(item).is_some() {
        return false;
    }
    if can_mega(item, attacker_name) {
        return false;
    }
    true
}

pub fn can_mega(item: Item, species: &str) -> bool {
    mega_stone_users(item).contains(&species)
}

pub fn locked_item_for_species(species: &str) -> Option<Item> {
    use Item::*;
    let item = match species {
        "Mega Abomasnow" => Abomasite,
        "Mega Absol" => Absolite,
        "Mega Absol Z" => AbsoliteZ,
        "Mega Aerodactyl" => Aerodactylite,
        "Mega Aggron" => Aggronite,
        "Mega Alakazam" => Alakazite,
        "Mega Altaria" => Altarianite,
        "Mega Ampharos" => Ampharosite,
        "Mega Audino" => Audinite,
        "Mega Banette" => Banettite,
        "Mega Barbaracle" => Barbaracite,
        "Mega Baxcalibur" => Baxcalibrite,
        "Mega Beedrill" => Beedrillite,
        "Mega Blastoise" => Blastoisinite,
        "Mega Blaziken" => Blazikenite,
        "Mega Camerupt" => Cameruptite,
        "Mega Chandelure" => Chandelurite,
        "Mega Charizard X" => CharizarditeX,
        "Mega Charizard Y" => CharizarditeY,
        "Mega Chesnaught" => Chesnaughtite,
        "Mega Chimecho" => Chimechite,
        "Mega Clefable" => Clefablite,
        "Mega Crabominable" => Crabominite,
        "Mega Delphox" => Delphoxite,
        "Mega Dragalge" => Dragalgite,
        "Mega Dragonite" => Dragoninite,
        "Mega Drampa" => Drampanite,
        "Mega Eelektross" => Eelektrossite,
        "Mega Emboar" => Emboarite,
        "Mega Excadrill" => Excadrite,
        "Mega Falinks" => Falinksite,
        "Mega Feraligatr" => Feraligite,
        "Mega Floette" => Floettite,
        "Mega Froslass" => Froslassite,
        "Mega Gallade" => Galladite,
        "Mega Garchomp" => Garchompite,
        "Mega Garchomp Z" => GarchompiteZ,
        "Mega Gardevoir" => Gardevoirite,
        "Mega Gengar" => Gengarite,
        "Mega Glalie" => Glalitite,
        "Mega Glimmora" => Glimmoranite,
        "Mega Golisopod" => Golisopite,
        "Mega Golurk" => Golurkite,
        "Mega Greninja" => Greninjite,
        "Mega Gyarados" => Gyaradosite,
        "Mega Hawlucha" => Hawluchanite,
        "Mega Heatran" => Heatranite,
        "Mega Heracross" => Heracronite,
        "Mega Houndoom" => Houndoominite,
        "Mega Kangaskhan" => Kangaskhanite,
        "Mega Latias" => Latiasite,
        "Mega Latios" => Latiosite,
        "Mega Lopunny" => Lopunnite,
        "Mega Lucario" => Lucarionite,
        "Mega Lucario Z" => LucarioniteZ,
        "Mega Malamar" => Malamarite,
        "Mega Manectric" => Manectite,
        "Mega Mawile" => Mawilite,
        "Mega Medicham" => Medichamite,
        "Mega Meganium" => Meganiumite,
        "Mega Meowstic" => Meowsticite,
        "Mega Metagross" => Metagrossite,
        "Mega Pidgeot" => Pidgeotite,
        "Mega Pinsir" => Pinsirite,
        "Mega Pyroar" => Pyroarite,
        "Mega Raichu X" => RaichuniteX,
        "Mega Raichu Y" => RaichuniteY,
        "Mega Sableye" => Sablenite,
        "Mega Salamence" => Salamencite,
        "Mega Sceptile" => Sceptilite,
        "Mega Scizor" => Scizorite,
        "Mega Scolipede" => Scolipite,
        "Mega Scovillain" => Scovillainite,
        "Mega Scrafty" => Scraftinite,
        "Mega Sharpedo" => Sharpedonite,
        "Mega Skarmory" => Skarmorite,
        "Mega Slowbro" => Slowbronite,
        "Mega Staraptor" => Staraptite,
        "Mega Starmie" => Starminite,
        "Mega Steelix" => Steelixite,
        "Mega Swampert" => Swampertite,
        "Mega Tatsugiri" => Tatsugirinite,
        "Mega Tyranitar" => Tyranitarite,
        "Mega Venusaur" => Venusaurite,
        "Mega Victreebel" => Victreebelite,
        _ => return Option::None,
    };
    Some(item)
}

fn mega_stone_users(item: Item) -> &'static [&'static str] {
    use Item::*;
    match item {
        Abomasite => &["Abomasnow"],
        Absolite | AbsoliteZ => &["Absol"],
        Aerodactylite => &["Aerodactyl"],
        Aggronite => &["Aggron"],
        Alakazite => &["Alakazam"],
        Altarianite => &["Altaria"],
        Ampharosite => &["Ampharos"],
        Audinite => &["Audino"],
        Banettite => &["Banette"],
        Barbaracite => &["Barbaracle"],
        Baxcalibrite => &["Baxcalibur"],
        Beedrillite => &["Beedrill"],
        Blastoisinite => &["Blastoise"],
        Blazikenite => &["Blaziken"],
        Cameruptite => &["Camerupt"],
        Chandelurite => &["Chandelure"],
        CharizarditeX | CharizarditeY => &["Charizard"],
        Chesnaughtite => &["Chesnaught"],
        Chimechite => &["Chimecho"],
        Clefablite => &["Clefable"],
        Crabominite => &["Crabominable"],
        Delphoxite => &["Delphox"],
        Dragalgite => &["Dragalge"],
        Dragoninite => &["Dragonite"],
        Drampanite => &["Drampa"],
        Eelektrossite => &["Eelektross"],
        Emboarite => &["Emboar"],
        Excadrite => &["Excadrill"],
        Falinksite => &["Falinks"],
        Feraligite => &["Feraligatr"],
        Floettite => &["Floette-Eternal", "Floette (Eternal Flower)"],
        Froslassite => &["Froslass"],
        Galladite => &["Gallade"],
        Garchompite | GarchompiteZ => &["Garchomp"],
        Gardevoirite => &["Gardevoir"],
        Gengarite => &["Gengar"],
        Glalitite => &["Glalie"],
        Glimmoranite => &["Glimmora"],
        Golisopite => &["Golisopod"],
        Golurkite => &["Golurk"],
        Greninjite => &["Greninja", "Greninja (Battle Bond)"],
        Gyaradosite => &["Gyarados"],
        Hawluchanite => &["Hawlucha"],
        Heatranite => &["Heatran"],
        Heracronite => &["Heracross"],
        Houndoominite => &["Houndoom"],
        Kangaskhanite => &["Kangaskhan"],
        Latiasite => &["Latias"],
        Latiosite => &["Latios"],
        Lopunnite => &["Lopunny"],
        Lucarionite | LucarioniteZ => &["Lucario"],
        Malamarite => &["Malamar"],
        Manectite => &["Manectric"],
        Mawilite => &["Mawile"],
        Medichamite => &["Medicham"],
        Meganiumite => &["Meganium"],
        Meowsticite => &[
            "Meowstic",
            "Meowstic-F",
            "Meowstic (Male)",
            "Meowstic (Female)",
        ],
        Metagrossite => &["Metagross"],
        Pidgeotite => &["Pidgeot"],
        Pinsirite => &["Pinsir"],
        Pyroarite => &["Pyroar"],
        RaichuniteX | RaichuniteY => &["Raichu"],
        Sablenite => &["Sableye"],
        Salamencite => &["Salamence"],
        Sceptilite => &["Sceptile"],
        Scizorite => &["Scizor"],
        Scolipite => &["Scolipede"],
        Scovillainite => &["Scovillain"],
        Scraftinite => &["Scrafty"],
        Sharpedonite => &["Sharpedo"],
        Skarmorite => &["Skarmory"],
        Slowbronite => &["Slowbro"],
        Staraptite => &["Staraptor"],
        Starminite => &["Starmie"],
        Steelixite => &["Steelix"],
        Swampertite => &["Swampert"],
        Tatsugirinite => &[
            "Tatsugiri-Curly",
            "Tatsugiri-Droopy",
            "Tatsugiri-Stretchy",
            "Tatsugiri",
            "Tatsugiri (Curly Form)",
            "Tatsugiri (Droopy Form)",
            "Tatsugiri (Stretchy Form)",
        ],
        Tyranitarite => &["Tyranitar"],
        Venusaurite => &["Venusaur"],
        Victreebelite => &["Victreebel"],
        _ => &[],
    }
}
