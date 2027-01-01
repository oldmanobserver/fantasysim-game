//! Physical furnishings shared by admission, inspection and drawing.
use super::*;
use services::Kind;
pub fn civic_height(k: Kind) -> usize {
    use Kind::*;
    match k {
        Stadium | Arena | Archery | RuneField | RaceTrack | Pavilion | Grove | SacredGrove
        | Moonwell | Druids | LifeTree => 1,
        University | Academy | Archive | Cathedral => 4,
        TownHall | Guild | Hospital | Watch | GreatForge | Engineering | Vault | Merchants
        | Runes | Masons | Ancestors => 3,
        Library | Bank | Temple | Granary | Forge | Fire | Kitchen | Shelter | Mint | Exchange => 2,
    }
}

impl City {
    pub fn workplace_storeys(&self, id: Id) -> usize {
        let city = self;
        if let Some(s) = city.world.services.sites.get(&id) {
            return if s.progress < 6 {
                1
            } else {
                civic_height(s.kind)
            };
        }
        let (Some(plot), Some(lot)) = (city.world.plots.get(&id), city.world.lots.get(&id)) else {
            return 1;
        };
        if !lot.built() {
            return 1;
        }
        let grade = city.business_stage(id).0;
        match lot.kind {
            Commerce if city.taproom(id).is_some() => 1 + usize::from(plot.depth > 1),
            Commerce if city.venue_kind(id) == "Inn" => {
                if grade >= 4 {
                    3
                } else {
                    2
                }
            }
            Commerce
                if grade >= 2
                    || (plot.depth > 1
                        && matches!(
                            city.venue_kind(id),
                            "Bakery" | "Restaurant" | "Banquet hall" | "Tea house" | "Brewery"
                        )) =>
            {
                2 + usize::from(grade >= 4) + usize::from(grade >= 6)
            }
            Industry if !city.extraction(id) && plot.width > 1 => 2 + usize::from(grade >= 4),
            Clinic if city.clinic_wing(id).is_some() => 2,
            School if city.classrooms(id) => 2,
            _ => 1,
        }
    }
}
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Station {
    Desk,
    Ledger,
    Strongbox,
    Scale,
    Press,
    Chart,
    Tools,
    Anvil,
    Hearth,
    Rune,
    Crystal,
    Stacks,
    Lectern,
    Pew,
    Candle,
    Memorial,
    Bed,
    Exam,
    Herbs,
    Well,
    Tree,
    Water,
    Arms,
    Rations,
    Grain,
    Bowl,
    Places,
    Wardrobe,
    Rock,
    Samples,
}
use Station::*;

pub fn wings(k: Kind) -> [[Station; 4]; 2] {
    use Kind::*;
    match k {
        TownHall => [[Desk, Ledger, Pew, Pew], [Chart, Stacks, Desk, Desk]],
        Bank => [
            [Scale, Ledger, Desk, Pew],
            [Strongbox, Strongbox, Ledger, Desk],
        ],
        Granary => [
            [Scale, Ledger, Grain, Rations],
            [Grain, Grain, Grain, Grain],
        ],
        Hospital => [[Exam, Herbs, Pew, Desk], [Bed, Bed, Bed, Bed]],
        University => [
            [Lectern, Chart, Desk, Desk],
            [Stacks, Samples, Desk, Ledger],
        ],
        Guild => [[Chart, Ledger, Pew, Desk], [Tools, Anvil, Samples, Desk]],
        Temple => [
            [Candle, Lectern, Pew, Pew],
            [Memorial, Stacks, Desk, Rations],
        ],
        Library => [[Stacks, Stacks, Desk, Ledger], [Stacks, Stacks, Desk, Desk]],
        Academy => [
            [Crystal, Lectern, Desk, Desk],
            [Rune, Stacks, Samples, Crystal],
        ],
        Forge => [[Anvil, Tools, Pew, Ledger], [Hearth, Water, Anvil, Tools]],
        Grove => [[Tree, Well, Herbs, Pew], [Herbs, Exam, Tree, Water]],
        Watch => [[Chart, Arms, Desk, Pew], [Arms, Wardrobe, Tools, Ledger]],
        Fire => [[Chart, Water, Desk, Tools], [Water, Tools, Water, Wardrobe]],
        Kitchen => [
            [Bowl, Rations, Places, Places],
            [Hearth, Grain, Water, Bowl],
        ],
        Shelter => [[Wardrobe, Water, Pew, Desk], [Bed, Bed, Bed, Bed]],
        Exchange => [
            [Scale, Samples, Desk, Ledger],
            [Stacks, Strongbox, Scale, Ledger],
        ],
        Mint => [
            [Scale, Press, Ledger, Samples],
            [Hearth, Strongbox, Press, Tools],
        ],
        Engineering => [[Chart, Tools, Desk, Desk], [Press, Anvil, Tools, Samples]],
        Merchants => [[Ledger, Chart, Pew, Pew], [Stacks, Stacks, Ledger, Ledger]],
        Cathedral => [[Candle, Candle, Pew, Pew], [Memorial, Lectern, Pew, Pew]],
        GreatForge => [[Anvil, Anvil, Tools, Water], [Hearth, Hearth, Anvil, Anvil]],
        Runes => [[Rune, Stacks, Desk, Tools], [Crystal, Anvil, Rune, Water]],
        Vault => [
            [Scale, Ledger, Arms, Desk],
            [Strongbox, Strongbox, Strongbox, Strongbox],
        ],
        Masons => [[Chart, Rock, Tools, Desk], [Rock, Press, Rock, Tools]],
        Ancestors => [
            [Memorial, Memorial, Pew, Pew],
            [Candle, Stacks, Ledger, Pew],
        ],
        SacredGrove => [[Tree, Tree, Well, Pew], [Herbs, Candle, Tree, Exam]],
        Moonwell => [[Well, Crystal, Pew, Ledger], [Well, Stacks, Crystal, Desk]],
        Archive => [
            [Stacks, Memorial, Desk, Ledger],
            [Stacks, Stacks, Ledger, Ledger],
        ],
        Druids => [[Tree, Lectern, Herbs, Pew], [Well, Herbs, Bowl, Exam]],
        LifeTree => [[Tree, Memorial, Tree, Pew], [Well, Tree, Herbs, Tree]],
        Stadium | Arena | Archery | RuneField | RaceTrack | Pavilion => {
            unreachable!("Open grounds have no cutaway")
        }
    }
}

// Keep reception at street level, with private work or equipment upstairs.
// The two wings have complementary programs on each floor.
pub fn program(kind: Kind, wing: usize, level: usize) -> [Station; 4] {
    use Kind::*;
    if level == 0 {
        return wings(kind)[wing];
    }
    let rooms = match (kind, level) {
        (Hospital, 1) => [[Exam, Herbs, Water, Desk], [Bed, Bed, Exam, Herbs]],
        (Hospital, _) => [[Bed, Bed, Water, Wardrobe], [Bed, Bed, Desk, Herbs]],
        (TownHall, 1) => [[Lectern, Chart, Pew, Pew], [Ledger, Desk, Stacks, Chart]],
        (TownHall, _) => [
            [Stacks, Stacks, Ledger, Strongbox],
            [Chart, Ledger, Desk, Arms],
        ],
        (Library, _) | (Archive, 1) => {
            [[Stacks, Chart, Desk, Ledger], [Stacks, Stacks, Desk, Desk]]
        }
        (Archive, 2) => [
            [Memorial, Chart, Ledger, Stacks],
            [Stacks, Ledger, Strongbox, Desk],
        ],
        (Archive, _) => [
            [Stacks, Strongbox, Stacks, Strongbox],
            [Lectern, Samples, Chart, Stacks],
        ],
        (University, 1) | (Academy, 1) => [
            [Chart, Lectern, Desk, Desk],
            [Samples, Stacks, Ledger, Desk],
        ],
        (University, 2) | (Engineering, 1) => [
            [Tools, Chart, Press, Samples],
            [Anvil, Samples, Tools, Ledger],
        ],
        (University, _) => [
            [Stacks, Stacks, Chart, Desk],
            [Lectern, Ledger, Stacks, Desk],
        ],
        (Academy, 2) | (Runes, 1) => [
            [Rune, Crystal, Samples, Chart],
            [Crystal, Tools, Rune, Stacks],
        ],
        (Academy, _) | (Runes, _) => [
            [Lectern, Chart, Crystal, Stacks],
            [Crystal, Crystal, Chart, Ledger],
        ],
        (Guild, 1) | (Masons, 1) | (Engineering, _) => {
            [[Chart, Samples, Tools, Desk], [Anvil, Tools, Press, Water]]
        }
        (Forge, _) | (GreatForge, 1) => {
            [[Tools, Press, Samples, Ledger], [Anvil, Water, Tools, Arms]]
        }
        (Bank, _) | (Vault, 1) | (Exchange, _) | (Mint, _) => [
            [Scale, Ledger, Samples, Desk],
            [Strongbox, Strongbox, Ledger, Scale],
        ],
        (Vault, _) => [
            [Arms, Strongbox, Ledger, Chart],
            [Strongbox, Arms, Strongbox, Strongbox],
        ],
        (Granary, _) => [[Grain, Scale, Grain, Ledger], [Grain, Grain, Grain, Grain]],
        (Kitchen, _) => [
            [Bowl, Places, Places, Places],
            [Water, Grain, Rations, Places],
        ],
        (Shelter, _) => [[Bed, Bed, Wardrobe, Water], [Bed, Bed, Bed, Bed]],
        (Temple, _) | (Cathedral, 1) | (Ancestors, 1) => [
            [Memorial, Candle, Pew, Pew],
            [Stacks, Ledger, Candle, Memorial],
        ],
        (Cathedral, 2) | (Ancestors, _) => [
            [Stacks, Ledger, Desk, Memorial],
            [Candle, Chart, Stacks, Desk],
        ],
        (Cathedral, _) => [
            [Candle, Lectern, Pew, Pew],
            [Candle, Candle, Memorial, Candle],
        ],
        (Watch, 1) | (Fire, _) => [[Chart, Tools, Arms, Ledger], [Bed, Bed, Wardrobe, Water]],
        (Watch, _) => [[Chart, Arms, Chart, Desk], [Arms, Chart, Tools, Arms]],
        (Merchants, 1) => [
            [Scale, Samples, Ledger, Chart],
            [Strongbox, Chart, Stacks, Desk],
        ],
        (Guild, _) | (GreatForge, _) | (Merchants, _) | (Masons, _) => [
            [Ledger, Chart, Desk, Desk],
            [Stacks, Samples, Ledger, Strongbox],
        ],
        _ => unreachable!("open grounds have no upper floor"),
    };
    rooms[wing]
}
