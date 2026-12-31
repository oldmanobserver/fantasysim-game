use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use Button::Breach;
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Tab {
    Frontiers,
    Expedition,
    Defense,
}
#[derive(Copy, Clone, PartialEq)]
pub(super) enum Command {
    Scout,
    NextSite,
    Allies,
    NextAlly,
    Accords,
    Forces,
    Locate,
    Recruit(Muster),
    Routes,
    Insurance,
    Joint,
    NextRoad,
    Aid,
    Contracts,
    Roster,
    Bounties,
    Ledger,
    Patrol,
    Toggle,
    Page(Tab),
    Party(ExpeditionAction),
    Order(DefenseAction),
    Watch,
    Look,
}
use Command::*;
pub(super) struct Menu {
    pub tab: Option<Tab>,
    pub look: bool,
    roster: bool,
    ledger: bool,
    allies: bool,
    peer: usize,
    accords: bool,
    forces: bool,
    security: bool,
    corridor: usize,
    site: usize,
    party: ExpeditionAction,
    defense: DefenseAction,
}
impl Default for Menu {
    fn default() -> Self {
        Self {
            tab: None,
            look: false,
            roster: false,
            ledger: false,
            allies: false,
            peer: 0,
            accords: false,
            forces: false,
            security: false,
            corridor: 0,
            site: 0,
            party: ExpeditionAction::Survey,
            defense: DefenseAction::Rally,
        }
    }
}
impl Menu {
    pub fn hint(&self) -> &'static str {
        match self.tab {
            Some(Tab::Expedition) => "Choose Mine in Land to build stairs, then survey.",
            Some(Tab::Frontiers) if self.allies => {
                "Delegate in World Atlas. Councils review alliances weekly."
            }
            Some(Tab::Frontiers) if self.accords => {
                "Towns negotiate after repeated clashes. Quiet days ease public pressure."
            }
            Some(Tab::Frontiers) if self.forces => {
                "Choose a pass. Locate troops centers the view on your company."
            }
            Some(Tab::Frontiers) => {
                "Keep a road near each ruin. Free companies choose their own trails."
            }
            _ => "Start a response with a staffed castle or mark your own roads.",
        }
    }
}
impl Meadow {
    pub(super) fn breach_command(&mut self, cmd: Command) {
        self.follow = None;
        self.build = None;
        self.tool = Inspect;
        let m = &mut self.breach;
        m.look = false;
        match cmd {
            Locate => {
                m.look = true;
                if let Some(unit) = local_column(self.realm.as_deref(), m.corridor) {
                    self.layer = 0;
                    self.flight = Default::default();
                    self.camera.target = point(unit.road[unit.progress as usize / 4]);
                    self.camera.radius = 9.;
                    self.zoom = 9.;
                }
            }
            Allies => {
                m.allies ^= true;
                m.look = true;
            }
            NextAlly => {
                m.peer = m.peer.wrapping_add(1);
                m.look = true;
            }
            Accords => {
                m.accords ^= true;
                m.look = true;
            }
            Forces => {
                m.accords = false;
                m.forces ^= true;
                m.look = true;
            }
            Recruit(order) => {
                self.city.muster_policy(order);
                m.look = true;
            }
            Routes => {
                m.security ^= true;
                m.look = true;
            }
            Insurance => {
                self.city.toggle_insurance();
                m.look = true;
            }
            Joint => {
                self.city.toggle_joint();
                m.look = true;
            }
            NextRoad => {
                m.corridor = m.corridor.wrapping_add(1);
                m.look = true;
            }
            Aid => {
                self.city.rescue_policy();
                m.look = true;
            }
            Contracts => {
                self.city.toggle_contracts();
                m.look = true;
            }
            Ledger | Bounties => {
                if cmd == Bounties {
                    self.city.toggle_bounties();
                    m.ledger = true;
                } else {
                    m.ledger ^= true;
                }
                m.roster = false;
                m.look = true;
                let b = &self.city.world.wilds.board;
                if let Some(at) = b
                    .active
                    .as_ref()
                    .map(|q| q.site)
                    .or_else(|| b.den.map(|d| d.0))
                    .filter(|_| m.ledger)
                {
                    self.selected = Some(at);
                    self.focus_property(at, true);
                    self.zoom = 13.;
                }
            }
            Roster => {
                m.ledger = false;
                m.roster ^= true;
                m.look = true;
            }
            Scout | NextSite | Page(Tab::Frontiers) => {
                m.tab = Some(Tab::Frontiers);
                m.security = false;
                m.allies = false;
                m.forces = false;
                m.accords = false;
                m.ledger = false;
                m.roster = false;
                m.look = true;
                let n = self.city.world.wilds.ruins.len();
                if cmd == Scout {
                    match self.city.scout_ruin() {
                        Ok(i) => m.site = i,
                        Err(e) => {
                            self.message = e;
                            self.hud = true;
                            return;
                        }
                    }
                } else if cmd == NextSite && n > 0 {
                    m.site = (m.site + 1) % n;
                }
                if let Some(r) = self.city.world.wilds.ruins.get(m.site) {
                    let id = r.at;
                    self.selected = Some(id);
                    self.focus_property(id, true);
                    self.zoom = 16.;
                }
            }
            Patrol => {
                m.look = true;
                self.city.world.wilds.patrols_disabled ^= true;
            }
            Toggle if m.tab.is_some() => *m = Menu::default(),
            Toggle => m.tab = Some(Tab::Expedition),
            Page(tab) => {
                m.tab = Some(tab);
                m.look = true;
            }
            Look => m.look = true,
            Watch => {
                m.look = true;
                if let Some(i) = self.city.party_at() {
                    self.follow = Some(Focus::Party);
                    self.layer = floor(i);
                    self.camera.target = point(i);
                    self.zoom = 13.;
                } else {
                    self.message = "Sponsor an expedition first".into();
                }
            }
            Party(k) => {
                m.party = k;
                if !matches!(k, ExpeditionAction::Survey | ExpeditionAction::Beneficiary) {
                    m.look = true;
                    if let Err(e) = self.city.expedition_action(self.selected.unwrap_or(0), k) {
                        self.message = e;
                    }
                }
            }
            Order(k) => {
                m.defense = k;
                if !matches!(
                    k,
                    DefenseAction::Rally | DefenseAction::Shelter | DefenseAction::Depot
                ) {
                    m.look = true;
                    if let Err(e) = self.city.defense_action(0, k) {
                        self.message = e;
                    }
                }
            }
        }
        self.refresh()
    }
    pub(super) fn breach_commit(&mut self, a: Id, _b: Id) {
        let m = &mut self.breach;
        self.selected = Some(a);
        if !m.look {
            let r = match m.tab.unwrap() {
                Tab::Expedition => self.city.expedition_action(a, m.party),
                Tab::Defense => self.city.defense_action(a, m.defense),
                Tab::Frontiers => Ok(()),
            };
            if let Err(e) = r {
                self.message = e;
            } else {
                m.look = true;
            }
        }
        self.refresh()
    }
    pub(super) fn capture_breach(&mut self, name: &str) {
        self.paused = true;
        self.clock = 0.;
        self.camera = home();
        self.flight = Default::default();
        self.layer = 0;
        self.follow = None;
        if name == "breach_party" {
            self.city = expedition_fixture();
            self.city.defense_action(0, DefenseAction::Threats).unwrap();
            for _ in 0..6 {
                self.city.step();
            }
            let id = self.city.party_at().unwrap();
            self.layer = 1;
            self.selected = Some(id);
            self.camera.target = point(id) - V::X * 4.4;
            self.camera.radius = 19.;
            self.act(Breach(Page(Tab::Expedition)));
        } else {
            self.city = City::new(46, self.city.capacity);
            let at = |x, z| tile(x, z).unwrap();
            let road = at(48, 50);
            self.act(Button::Tool(Road));
            self.commit(at(28, 50), at(68, 50));
            self.act(Button::Tool(Homes));
            self.commit(at(38, 51), at(56, 52));
            self.act(Button::Tool(Commerce));
            self.commit(at(43, 43), at(51, 49));
            for (x, z, k) in [
                (40, 48, CastleKind::Keep),
                (57, 47, CastleKind::Refuge),
                (48, 46, CastleKind::Citadel),
            ] {
                self.act(Button::Estate(k));
                self.commit(at(x, z), at(x, z));
                assert!(self.city.estate_at(at(x, z)).is_some());
            }
            if name != "breach_plan" {
                for _ in 0..36 {
                    self.city.step();
                }
            }
            self.camera.target = point(at(48, 46)) + V::Y * 1.7 + V::X;
            self.camera.radius = 38.;
            self.camera.pitch = 0.83;
            self.camera.yaw = 0.16;
            self.act(Button::Tool(Inspect));
            self.selected = Some(at(48, 46));
            match name {
                "breach_loft" => {
                    self.act(Button::Level(3));
                    self.camera.radius = 17.;
                    self.camera.pitch = 1.03;
                }
                "breach_defense" => {
                    self.act(Breach(Page(Tab::Defense)));
                    self.act(Breach(Order(DefenseAction::Start)));
                    assert!(self.city.world.defense.active);
                    for _ in 0..4 {
                        self.city.step();
                    }
                    self.camera.target = point(road) + V::Y * 2. + V::X * 4.;
                    self.camera.radius = 69.;
                }
                "breach_castle" => {
                    self.camera.target += V::X * 4.;
                    self.camera.radius = 68.;
                    self.camera.yaw = 0.065;
                }
                _ => {}
            }
        }
        self.zoom = self.camera.radius;
        self.refresh();
    }
}
fn cave_map(seed: u32, c: &mut Canvas<Button>, r: &Ruin, w: &Wilds) {
    let m = &r.mission;
    let team = r
        .company
        .filter(|_| r.returned.is_none())
        .map(|k| &w.teams[k as usize]);
    let active = team
        .filter(|t| {
            !t.retreat
                && !m.carrying
                && r.found.is_none()
                && t.progress + 1 == t.route.len()
                && t.study > 0
        })
        .map(|t| usize::from(r.depth(t).saturating_sub(1)));
    let paths = r.passages(seed);
    let mid = 510.;
    let base = mid - ((paths.len() - 1) as f32) * 23.;
    c.panel([269., 383., 615., 226.], BG);
    c.text(288., 398., 1, "DRAKE CAVE", GOLD);
    c.text(674., 400., 0, &format!("{} rooms mapped", m.mapped), SOFT);
    let slate = [0.095, 0.17, 0.19];
    if m.mapped > 0 {
        for x in [442., 704.] {
            c.rect([x, base, 3., 2. * (mid - base) + 3.], slate);
        }
        for x in [420., 704.] {
            c.rect([x, mid, 25., 3.], slate);
        }
    }
    let mut node = |x: f32, y: f32, width: f32, label: &str, chosen: bool, here: bool| {
        let color = if here {
            GOLD
        } else if chosen {
            [0.13, 0.46, 0.38]
        } else {
            slate
        };
        c.rect([x, y - 18., width, 36.], color);
        c.rect([x + 2., y - 16., width - 4., 32.], [0.024, 0.05, 0.06]);
        c.center(
            x + width / 2.,
            y - 8.,
            0,
            label,
            if here {
                GOLD
            } else if chosen {
                WHITE
            } else {
                SOFT
            },
        );
    };
    node(
        285.,
        mid,
        136.,
        if m.mapped > 0 { ROOMS[0] } else { "Entrance" },
        m.mapped > 0,
        active == Some(0),
    );
    node(
        729.,
        mid,
        136.,
        if m.mapped == 3 {
            ROOMS[2]
        } else {
            "Unexplored"
        },
        m.mapped == 3,
        active == Some(2),
    );
    for (i, path) in paths.iter().enumerate() {
        let chosen = m.passage == Some(*path);
        let y = base + i as f32 * 46.;
        node(
            444.,
            y,
            262.,
            if m.mapped > 0 { path.name() } else { "?" },
            chosen,
            chosen && active == Some(1),
        );
    }
    let status = if let Some(id) = m.stranded {
        format!(
            "Rescue   {}   /   Depth {}",
            VOLUNTEERS[id as usize], m.depth
        )
    } else if r.cache() && r.returned.is_some() {
        "Rare equipment delivered".into()
    } else if r.found.is_some() {
        "Vault cleared".into()
    } else if m.withdrawn.is_some() {
        "Expedition recalled".into()
    } else {
        match m.passage {
            Some(Passage::Cache) => format!("Armory lock {}/4   /   +1 risk", m.lock),
            Some(Passage::Gallery) => "Shelter   /   +1 defense".into(),
            Some(Passage::Chute) => "Shortcut   /   Fast descent".into(),
            None => "The party chooses a route at the fork.".into(),
        }
    };
    c.center(576., 583., 0, &status, WHITE);
}
fn local_column(realm: Option<&connected::Realm>, index: usize) -> Option<&connected::Column> {
    let book = &realm?.book;
    let id = book.members[book.active].id;
    let mut passes = book.security.camps.iter().filter(|c| c.towns.contains(&id));
    let pass = passes.nth(index.checked_rem(passes.clone().count())?)?;
    pass.border.columns[usize::from(pass.towns[1] == id)].as_ref()
}
fn allies_panel(c: &mut Canvas<Button>, g: &Meadow, index: usize) -> Vec<String> {
    let Some(realm) = &g.realm else {
        return vec!["Link towns in World Atlas.".into()];
    };
    let book = &realm.book;
    let here = &book.members[book.active];
    let mut peers = book
        .members
        .iter()
        .enumerate()
        .filter(|(_, m)| m.id != here.id);
    let count = peers.clone().count();
    if count == 0 {
        return vec!["Link another town.".into()];
    }
    let (j, other) = peers.nth(index % count).unwrap();
    let ids = [here.id, other.id];
    let camp = book
        .security
        .camps
        .iter()
        .find(|p| p.towns.contains(&ids[0]) && p.towns.contains(&ids[1]));
    let tick = book.tick;
    let towns = [&g.city, realm.town(&g.city, j)];
    let risk = if towns.iter().all(|t| t.threats_enabled()) {
        camp.map_or(0, |p| p.risk(tick))
    } else {
        0
    };
    let gov = [&here.government, &other.government];
    let r = gov[0].relation(ids[1]);
    let votes = [0, 1].map(|s| gov[s].outlook(ids[1 - s], tick, risk, towns[s].customs_closed()));
    let choices = realm.alliance_choices(&g.city);
    let allies = gov[0].ties.values().filter(|r| r.regional.active()).count();
    let treaty = camp.map(|p| &p.border.peace);
    let mut lines = vec![
        format!("Map {}   /   Allies {}", here.id, allies),
        format!("Map {}   /   {} of {}", other.id, index % count + 1, count),
        if r.regional.active() {
            format!(
                "Allied day {} / {}d priority",
                r.regional.since / connected::DAY,
                r.regional.commitment_days(tick)
            )
        } else if r.regional.pending {
            "First vote passed".into()
        } else {
            "No regional alliance".into()
        },
        if r.memory.mutual(tick) {
            "Two-way trade active"
        } else {
            "No recent two-way trade"
        }
        .into(),
        format!(
            "Risk {risk} / Picks {} + {}",
            if choices[book.active].contains(&other.id) {
                "Yes"
            } else {
                "No"
            },
            if choices[j].contains(&here.id) {
                "Yes"
            } else {
                "No"
            }
        ),
        if connected::shared_watch(&book.members, ids) {
            "Common ally on watch"
        } else {
            "No common watch"
        }
        .into(),
        treaty.filter(|p| p.until > tick).map_or_else(
            || "No active peace treaty".into(),
            |p| {
                format!(
                    "Peace   {} days left",
                    (p.until - tick).div_ceil(connected::DAY)
                )
            },
        ),
        treaty.map_or_else(String::new, |p| {
            format!("Renewed {}   Lapsed {}", p.renewals, p.lapses)
        }),
    ];
    c.panel([265., 416., 620., 193.], BG);
    c.text(290., 434., 2, "Council support", GOLD);
    c.text(670., 441., 0, "Renew at 35 / 100", SOFT);
    for s in [0, 1] {
        let v = votes[s];
        let rel = gov[s].relation(ids[1 - s]);
        lines.push(format!(
            "Map {}   {}",
            ids[s],
            if v.consents() {
                "Would renew"
            } else {
                v.reason()
            }
        ));
        lines.push(format!(
            "Trust {}   Resentment {}",
            rel.trust,
            rel.memory.grievance(tick)
        ));
        let y = 486. + s as f32 * 55.;
        c.text(290., y, 1, &format!("Map {}", ids[s]), WHITE);
        c.rect([401., y + 3., 378., 14.], [0.12, 0.18, 0.19]);
        if v.score > 0 {
            c.rect(
                [401., y + 3., 3.78 * f32::from(v.score), 14.],
                if v.consents() {
                    [0.29, 0.76, 0.63]
                } else {
                    [0.94, 0.41, 0.21]
                },
            );
        }
        c.rect([533., y, 2., 20.], GOLD);
        c.text(799., y, 1, &v.score.to_string(), WHITE);
    }
    lines
}
fn peace_panel(c: &mut Canvas<Button>, g: &Meadow, index: usize) -> Vec<String> {
    let Some(realm) = &g.realm else {
        return vec!["Link towns in World Atlas.".into()];
    };
    let book = &realm.book;
    let id = book.members[book.active].id;
    let mut passes = book.security.camps.iter().filter(|c| c.towns.contains(&id));
    let total = passes.clone().count();
    if total == 0 {
        return vec![
            "No frontier passes.".into(),
            "Trade through market gates".into(),
            "with threats on both sides.".into(),
        ];
    }
    let camp = passes.nth(index % total).unwrap();
    let b = &camp.border;
    let p = &b.peace;
    let [a, z] = camp.towns;
    let status = if let Some(sender) = p.proposer {
        format!("Map {sender} offers peace")
    } else if p.until > book.tick {
        format!(
            "Peace   /   {} days left",
            (p.until - book.tick).div_ceil(connected::DAY)
        )
    } else if b.truce_until > book.tick {
        "Short truce".into()
    } else if b.contesting {
        "Armed dispute".into()
    } else {
        "No active treaty".into()
    };
    let mut lines = vec![
        format!("Pass {} of {total}   /   {a} - {z}", index % total + 1),
        status,
        format!("Clashes {}   Signed {}", b.battles, p.signed),
        format!("Declined {}   Renewed {}", p.rejected, p.renewals),
        p.victor.map_or_else(
            || {
                if b.battles == 0 {
                    "No battle yet".into()
                } else {
                    "Last battle drawn".into()
                }
            },
            |v| format!("Map {v} held ground"),
        ),
        "Last outpost disruption".into(),
        match p.damaged.iter().position(Option::is_some) {
            Some(s) => format!("Map {} / site {}", camp.towns[s], p.damaged[s].unwrap()),
            None => "None".into(),
        },
        "Latest agreement".into(),
        format!("Payments reviewed {}/4", p.rounds),
        p.recipient.map_or_else(
            || "No reparations".into(),
            |r| format!("Map {r} received {} crowns", p.paid),
        ),
    ];
    c.panel([265., 416., 620., 193.], BG);
    c.text(290., 434., 2, "War weariness", GOLD);
    c.text(675., 441., 0, "Talks at 45 / 100", SOFT);
    for (s, map) in camp.towns.iter().enumerate() {
        let w = p.weariness[s];
        let y = 487. + s as f32 * 54.;
        c.text(290., y, 1, &format!("Map {map}"), WHITE);
        c.rect([401., y + 3., 378., 14.], [0.12, 0.18, 0.19]);
        if w > 0 {
            c.rect(
                [401., y + 3., 3.78 * f32::from(w), 14.],
                if w >= 45 {
                    [0.94, 0.41, 0.21]
                } else {
                    [0.29, 0.76, 0.63]
                },
            );
        }
        c.rect([571., y, 2., 20.], GOLD);
        c.text(799., y, 1, &format!("{w}%"), WHITE);
        lines.push(format!("Map {map} relief   {} crowns", p.relief[s]));
    }
    lines
}
fn muster_panel(c: &mut Canvas<Button>, g: &Meadow, index: usize) -> Vec<String> {
    let m = &g.city.world.wilds.militia;
    let mut lines = vec![
        format!("Muster   {} / {} ready", m.ready, m.cap()),
        format!(
            "Training {}/2   Eligible {}",
            m.training,
            g.city.militia_capacity()
        ),
        format!("Pay {} crowns   Wounded {}", m.spent, m.wounded.len()),
        format!("Used {} grain / {} tools", m.rations, m.equipment),
        if !g.city.threats_enabled() {
            "Peaceful / stood down"
        } else if m.budget == 0 {
            "Choose funding to recruit"
        } else if g.city.world.finance.unlimited {
            "Free muster in sandbox"
        } else {
            "Treasury floor   500 crowns"
        }
        .into(),
    ];
    let Some(realm) = &g.realm else {
        lines.push("Link towns in World Atlas.".into());
        return lines;
    };
    let book = &realm.book;
    let id = book.members[book.active].id;
    let passes: Vec<_> = book
        .security
        .camps
        .iter()
        .filter(|camp| camp.towns.contains(&id))
        .collect();
    if passes.is_empty() {
        lines.extend([
            "Trade through market gates.".into(),
            "Enable threats at both ends.".into(),
        ]);
        return lines;
    }
    let camp = passes[index % passes.len()];
    let b = &camp.border;
    let march = &b.campaign;
    let [a, z] = camp.towns;
    use connected::Control::*;
    let state = match b.control {
        First => format!("Map {a} holds the pass"),
        Second => format!("Map {z} holds the pass"),
        Open => "Unclaimed pass".into(),
        Shared => "Shared pass".into(),
        Disputed => format!("Dispute   day {} / 3", b.disputed_days),
    };
    let days = |t: u64| t.saturating_sub(book.tick).div_ceil(connected::DAY);
    let status = if b.peace.proposer.is_some() {
        "Peace talks underway".into()
    } else if b.peace.until > book.tick {
        format!("Peace   {} days left", days(b.peace.until))
    } else if b.contesting {
        "Armed claim underway".into()
    } else if days(march.secured_until) > 0 {
        format!("Safe for {} days", days(march.secured_until))
    } else if days(march.regroup_until) > 0 {
        format!("Regroup for {} days", days(march.regroup_until))
    } else if let Some(leader) = march.side {
        format!("Map {leader} leads   day {} / 3", march.days)
    } else {
        if b.columns.iter().flatten().any(|u| !u.returning) {
            "March to stronghold"
        } else {
            "No active campaign"
        }
        .into()
    };
    lines.extend([
        format!(
            "Pass {} of {}   /   {a} - {z}",
            index % passes.len() + 1,
            passes.len()
        ),
        state,
        format!("Disputes {}   Battles {}", b.disputes, b.battles),
        if b.pact {
            "Defense pact active"
        } else {
            "No defense pact"
        }
        .into(),
        status,
        format!("Won {}   Lost {}", march.wins, march.defeats),
        if days(b.truce_until) > 0 {
            format!("Truce   {} days", days(b.truce_until))
        } else {
            format!("Total wounded   {}", m.casualties)
        },
    ]);
    c.panel([265., 416., 620., 193.], BG);
    c.text(290., 435., 2, camp.faction(), GOLD);
    let risk = camp.risk(book.tick);
    c.text(670., 440., 0, &format!("Camp strength   {risk}/10"), WHITE);
    for k in 0..10 {
        c.rect(
            [290. + k as f32 * 57., 479., 53., 9.],
            if k < risk {
                [0.89, 0.22, 0.08]
            } else {
                [0.09, 0.14, 0.16]
            },
        );
    }
    for (i, town) in camp.towns.iter().enumerate() {
        let x = 290. + i as f32 * 305.;
        c.text(
            x,
            517.,
            1,
            &format!("Map {town}   /   {} troops", b.troops[i]),
            WHITE,
        );
        let label = if b.shortage[i] != connected::Shortage::None {
            format!("Need {:?}", b.shortage[i])
        } else if let Some(unit) = &b.columns[i] {
            let pct = 100 * unit.progress / unit.end().max(1);
            if unit.blocked {
                "Road blocked".into()
            } else if unit.returning {
                format!("Returning   {}%", 100 - pct)
            } else if unit.progress == unit.end() {
                "At pass".into()
            } else {
                format!("Marching   {pct}%")
            }
        } else {
            "At home".into()
        };
        c.text(x, 581., 0, &label, SOFT);
        for k in 0..3 {
            c.rect(
                [x + k as f32 * 86., 561., 80., 12.],
                if k < b.troops[i] {
                    [0.21, 0.72, 0.55]
                } else {
                    [0.09, 0.14, 0.16]
                },
            );
        }
    }
    lines
}
fn security_panel(c: &mut Canvas<Button>, g: &Meadow, index: usize) -> Vec<String> {
    let Some(realm) = &g.realm else {
        return vec![
            "Link towns in World Atlas.".into(),
            "Connect markets and gates.".into(),
            "Enable threats in both towns".into(),
            "to allow bandit attacks.".into(),
        ];
    };
    let book = &realm.book;
    let here = book.members[book.active].id;
    let s = &book.security;
    let mut lines = vec![
        format!("Shared pool   {} crowns", s.pool()),
        format!("Premiums {}   Claims {}", s.premiums, s.claims),
    ];
    let list: Vec<_> = s
        .camps
        .iter()
        .filter(|camp| camp.towns.contains(&here))
        .collect();
    if list.is_empty() {
        lines.extend([
            "No contested roads yet.".into(),
            "Connect both market gates.".into(),
            "Start trade with threats".into(),
            "enabled at both ends.".into(),
        ]);
        return lines;
    }
    let camp = list[index % list.len()];
    let [a, b] = camp.towns;
    let risk = camp.risk(book.tick);
    let peer = if here == a { b } else { a };
    let j = book.members.iter().position(|m| m.id == peer).unwrap();
    let other = realm.town(&g.city, j);
    let sanctioned = book.members[j].government.sanctions(here)
        || book.members[book.active].government.sanctions(peer);
    let remaining = camp.until.saturating_sub(book.tick);
    lines.extend([
        format!(
            "Route {} of {}   /   {} - {}",
            index % list.len() + 1,
            list.len(),
            a,
            b
        ),
        format!("Raids {}   Stolen {}", camp.raids, camp.stolen),
        format!("Repelled {}   Patrols {}", camp.repelled, camp.patrols),
        format!("Road cover   {} ticks", remaining),
        if sanctioned {
            "Sanctions block renewal".into()
        } else if other.world.wilds.board.joint {
            "Partner agrees to patrols".into()
        } else {
            "Partner patrols off".into()
        },
        if g.city.threats_enabled() && other.threats_enabled() {
            "Both towns allow threats".into()
        } else {
            "Threats suspended".into()
        },
        "Last bids / contracts won".into(),
    ]);
    for i in 0..2 {
        let price = if camp.bids[i] == 0 {
            "-".to_string()
        } else {
            format!("{} crowns", camp.bids[i])
        };
        lines.push(format!(
            "{}   {} / {}",
            connected::COMPANIES_ON_ROAD[i],
            price,
            camp.wins[i]
        ));
    }
    lines.push("Town warden   3 crowns".into());
    let load = book
        .lines
        .iter()
        .filter(|l| l.key.includes(a) && l.key.includes(b))
        .find_map(|l| l.load.as_ref());
    if let Some(x) = load {
        lines.push(format!("Cargo {}   Lost {}", x.qty, x.stolen));
    }
    let gold = GOLD;
    c.panel([265., 416., 620., 193.], BG);
    c.text(288., 434., 2, camp.faction(), gold);
    c.text(677., 439., 0, &format!("Camp strength   {risk}/10"), WHITE);
    for k in 0..10 {
        c.rect(
            [290. + k as f32 * 57.2, 477., 53., 9.],
            if k < risk {
                [0.89, 0.22, 0.08]
            } else {
                [0.09, 0.14, 0.16]
            },
        );
    }
    c.rect(
        [378., 528., 393., 4.],
        if remaining > 0 {
            [0.07, 0.58, 0.43]
        } else {
            [0.29, 0.25, 0.17]
        },
    );
    c.text(290., 521., 0, &format!("Town {a}"), WHITE);
    c.text(785., 521., 0, &format!("Town {b}"), WHITE);
    for dx in [-32., 0., 32.] {
        let x = 574. + dx;
        c.triangle(
            [[x - 17., 539.], [x, 507.], [x + 17., 539.]],
            if risk > 0 { [0.73, 0.18, 0.05] } else { SOFT },
        );
        c.triangle([[x - 6., 539.], [x, 521.], [x + 6., 539.]], BG);
    }
    let event = book.events.iter().rev().find(|e| {
        e.key.includes(a)
            && e.key.includes(b)
            && (e.detail.contains("stole") || e.detail.contains("repelled"))
    });
    c.center(
        575.,
        564.,
        0,
        event.map_or("No reported encounters", |e| e.detail.as_str()),
        SOFT,
    );
    lines
}
pub(super) fn controls(c: &mut Canvas<Button>, g: &Meadow) {
    let m = &g.breach;
    let Some(tab) = m.tab else {
        c.button(
            [512., 164., 240., 33.],
            "C   Expeditions & defense",
            Breach(Toggle),
            false,
        );
        if g.city.party_at().is_some() {
            c.button(
                [758., 164., 148., 33.],
                g.city.party_state(),
                Breach(Page(Tab::Expedition)),
                false,
            );
        }
        return;
    };
    c.button([248., 164., 117., 33.], "C   Exit", Breach(Toggle), false);
    for (i, (label, t)) in [
        ("Expedition", Tab::Expedition),
        ("Defense", Tab::Defense),
        ("Frontiers", Tab::Frontiers),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [371. + i as f32 * 181., 164., 175., 33.],
            label,
            Breach(Page(t)),
            tab == t,
        );
    }
    for area in [[16., 82., 217., 539.], [926., 82., 338., 539.]] {
        c.panel(area, BG);
        c.buttons.push((area, Button::Ignore));
    }
    c.text(
        30.,
        100.,
        1,
        match tab {
            Tab::Frontiers => "Surface ruins",
            Tab::Expedition => "Mine expeditions",
            Tab::Defense => "City defense",
        },
        GOLD,
    );
    if g.lesson.is_none() && !m.security && !m.forces && !m.allies && !m.ledger {
        ribbon::frame(c, [248., 73., 657., 75.]);
        c.text(264., 83., 2, "Exploration and defense", GOLD);
        c.text(
            264.,
            115.,
            0,
            match tab {
                Tab::Expedition => {
                    "Underground expeditions need stairs. Choose Frontiers for surface ruins."
                }
                Tab::Frontiers => {
                    "Scout once. Keep access clear and companies will explore on their own."
                }
                Tab::Defense => "Protect your roads and explorers. Hostile threats are optional.",
            },
            WHITE,
        );
    }
    let mut y = 132.;
    let mut tool = |label: &str, cmd, sel| {
        c.button([26., y, 197., 32.], label, Breach(cmd), sel);
        y += 36.;
    };
    let id = g.selected.unwrap_or(0);
    let (title, lines, tips) = match tab {
        Tab::Frontiers if m.allies => {
            tool("Back to frontiers", Allies, false);
            tool("Next town", NextAlly, false);
            (
                "Regional alliances",
                allies_panel(c, g, m.peer),
                [
                    "Two weekly votes to join.",
                    "Renewal needs 35 each.",
                    "Both must pick each other.",
                    "84 days of ally priority.",
                ],
            )
        }
        Tab::Frontiers if m.accords => {
            tool("Back to defense", Accords, false);
            tool("Next pass", NextRoad, false);
            (
                "Peace accords",
                peace_panel(c, g, m.corridor),
                [
                    "Talks at 45% weariness.",
                    "Peace lasts 28 days.",
                    "Relief goes to poor homes.",
                    "Towns retain 500 crowns.",
                ],
            )
        }
        Tab::Frontiers if m.forces => {
            let local = &g.city.world.wilds.militia;
            tool("Back to frontiers", Forces, false);
            tool("Next pass", NextRoad, false);
            tool("Peace accords", Accords, false);
            if local_column(g.realm.as_deref(), m.corridor).is_some() {
                tool("Locate troops", Locate, false);
            }
            tool(
                [
                    "Funding OFF",
                    "Watch   6 crowns per week",
                    "Levy   12 crowns per week",
                ][local.budget as usize],
                Recruit(Muster::Budget),
                local.budget > 0,
            );
            for (label, order, on) in [
                ("Claims", Muster::Claims, local.claims),
                ("Defense pact", Muster::Pact, local.pact),
                ("Campaigns", Muster::Campaign, local.campaign),
                ("Armed claims", Muster::Contest, local.contest),
            ] {
                tool(
                    &format!("{label} {}", if on { "ON" } else { "OFF" }),
                    Recruit(order),
                    on,
                );
            }
            let hostile = g.city.threats_enabled();
            tool(
                if hostile { "Threats ON" } else { "Threats OFF" },
                Order(DefenseAction::Threats),
                hostile,
            );
            (
                "Frontier defense",
                muster_panel(c, g, m.corridor),
                [
                    "Weekly pay   2 crowns per guard",
                    "1 tool per departing guard",
                    "1 grain per guard per day",
                    "Armed claims need both.",
                ],
            )
        }
        Tab::Frontiers if m.security => {
            let b = &g.city.world.wilds.board;
            tool("Back to frontiers", Routes, false);
            tool("Next route", NextRoad, false);
            tool(
                if b.insure {
                    "Insurance ON"
                } else {
                    "Insurance OFF"
                },
                Insurance,
                b.insure,
            );
            tool(
                if b.joint {
                    "Joint patrols ON"
                } else {
                    "Joint patrols OFF"
                },
                Joint,
                b.joint,
            );
            tool(
                if b.enabled {
                    "Bounties ON"
                } else {
                    "Bounties OFF"
                },
                Bounties,
                b.enabled,
            );
            let hostile = g.city.threats_enabled();
            tool(
                if hostile { "Threats ON" } else { "Threats OFF" },
                Order(DefenseAction::Threats),
                hostile,
            );
            let lines = security_panel(c, g, m.corridor);
            (
                "Route security",
                lines,
                [
                    "Insurance costs 5% extra.",
                    "Claims use pooled funds.",
                    "Patrols need both towns.",
                    "Each pays 2 crowns for 7 days.",
                ],
            )
        }
        Tab::Frontiers => {
            let w = &g.city.world.wilds;
            let threats = g.city.threats_enabled();
            tool("Scout ruins   40", Scout, false);
            tool("Next site", NextSite, false);
            tool("Route security", Routes, false);
            tool("Frontier defense", Forces, false);
            tool("Regional alliances", Allies, false);
            tool(
                if m.ledger {
                    "Site journal"
                } else {
                    "Bounty board"
                },
                Ledger,
                m.ledger,
            );
            tool(
                if w.board.enabled {
                    "Bounties ON"
                } else {
                    "Bounties OFF"
                },
                Bounties,
                w.board.enabled,
            );
            tool(w.rescue.label(), Aid, w.rescue != Rescue::Guild);
            tool(
                if w.contracts {
                    "Contracts ON"
                } else {
                    "Contracts OFF"
                },
                Contracts,
                w.contracts,
            );
            tool(
                if m.roster {
                    "Site journal"
                } else {
                    "Volunteers"
                },
                Roster,
                m.roster,
            );
            tool(
                if threats {
                    "Threats   ON"
                } else {
                    "Threats   OFF"
                },
                Order(DefenseAction::Threats),
                threats,
            );
            tool(
                if w.patrols_disabled {
                    "Keep patrols OFF"
                } else {
                    "Keep patrols ON"
                },
                Patrol,
                !w.patrols_disabled,
            );
            let mut lines = vec![
                "Build a road and homes.".into(),
                "Scout open land near a road.".into(),
                "Or clear a completed castle.".into(),
                "Free companies seek relics.".into(),
                "".into(),
                format!(
                    "Guild fund   {} crowns",
                    g.city.world.associations.guild_fund()
                ),
                "Contracts cost 10 to 14 crowns.".into(),
                "Serve homes with a Guild.".into(),
                "Need members, influence 10".into(),
                "and a limited treasury.".into(),
                "P > Peoples > Associations".into(),
            ];
            if let Some(r) = w.ruins.get(m.site) {
                lines = vec![
                    format!(
                        "Site {} of {}   /   Day {}",
                        m.site + 1,
                        w.ruins.len(),
                        r.founded
                    ),
                    r.former.map_or(
                        if r.cave() {
                            "Drake cave"
                        } else {
                            "Ancient ruin"
                        }
                        .into(),
                        |k| format!("Your former {k:?}"),
                    ),
                    format!("Location {}, {}", r.at % SIDE, r.at / SIDE),
                    if threats && r.found.is_none() {
                        format!("{} x{}  Risk {}/8", r.beast(), r.beasts, r.pressure)
                    } else {
                        "Peaceful survey".into()
                    },
                    if r.contract {
                        format!(
                            "{} {}   {} crowns each",
                            if r.artisan { "Artisan" } else { "Merchant" },
                            r.job.label(),
                            r.job.pay()
                        )
                    } else {
                        format!("Retreat costs   {} crowns", r.losses)
                    },
                ];
                if let Some([a, b]) = r.party {
                    lines.push(format!(
                        "{} and {}",
                        VOLUNTEERS[a as usize], VOLUNTEERS[b as usize]
                    ));
                    lines.push(format!(
                        "{} / {}",
                        CALLINGS[a as usize % 3],
                        CALLINGS[b as usize % 3]
                    ));
                }
                if threats && r.found.is_none() {
                    lines.push(format!(
                        "Escort +{}   Warden +{}",
                        r.response,
                        r.skill(&w.heroes, 2)
                    ));
                }
                if let Some(id) = r.mission.stranded {
                    lines.push(format!(
                        "{}  {}",
                        if r.mission.carrying {
                            "Evacuating"
                        } else {
                            "Rescue needed"
                        },
                        VOLUNTEERS[id as usize]
                    ));
                } else if r.mission.rescues > 0 {
                    lines.push(format!("Rescues   {}", r.mission.rescues));
                }
                if let Some(i) = r.company {
                    let t = &w.teams[i as usize];
                    lines.push(format!(
                        "{}   Experience {}",
                        COMPANIES[i as usize], t.experience
                    ));
                    if let Some(day) = r.found {
                        lines.push(format!("Day {day}   {}", r.relic()));
                    }
                    if let Some(day) = r.returned {
                        lines.push(format!("Day {day}   +{} research", r.reward()));
                        lines.push("Filed in the history book".into());
                    } else if !g.city.passable_trail(&t.route) {
                        lines.push("Trail blocked. Clear a path.".into());
                    } else {
                        let guard = g.city.guard_bonus(t.route[0]);
                        lines.push(format!(
                            "Base 3 + Experience {} + guards {guard}",
                            t.experience.min(5)
                        ));
                        lines.push(if t.retreat {
                            "Withdrawing".into()
                        } else if r.mission.carrying {
                            "Carrying survivor home".into()
                        } else if r.mission.stranded.is_some() {
                            "Rescue in progress".into()
                        } else if r.found.is_some() {
                            match r.job {
                                QuestKind::Escort => "Escorting courier",
                                QuestKind::Patrol => "Filing trail report",
                                QuestKind::Relic => "Returning with relic",
                            }
                            .into()
                        } else if t.progress + 1 == t.route.len() {
                            format!(
                                "{}   {}/12",
                                match r.job {
                                    QuestKind::Escort => "Finding courier",
                                    QuestKind::Patrol => "Patrolling",
                                    QuestKind::Relic => "Searching",
                                },
                                t.study
                            )
                        } else {
                            format!("Trail   {} of {}", t.progress + 1, t.route.len())
                        });
                    }
                } else if let Some(day) = r.mission.withdrawn {
                    lines.push(format!("Day {day}   Recalled"));
                    lines.push("Bounty spent on relief".into());
                } else if !g.city.ruins_clear(r.at) {
                    lines.push("Buried under development".into());
                } else {
                    lines.push(g.city.departure_status(r, g.paused).into());
                }
            }
            if let Some(r) = w
                .ruins
                .get(m.site)
                .filter(|r| r.dungeon() && !m.roster && !m.ledger)
            {
                cave_map(g.city.world.seed, c, r, w);
            }
            if m.roster {
                lines = vec![
                    format!(
                        "Merchants {}   Artisans {}",
                        g.city.world.associations.guild_fund(),
                        g.city.world.associations.artisan_fund()
                    ),
                    "Name / Role / Level / Gear / Experience / crowns".into(),
                ];
                for (i, h) in w.heroes.iter().enumerate() {
                    let rest = h.ready.saturating_sub(g.city.world.ticks);
                    lines.push(
                        if w.ruins.iter().any(|r| r.mission.stranded == Some(i as u8)) {
                            format!("{} needs rescue", VOLUNTEERS[i])
                        } else if rest > 0 {
                            format!("{} rests {} ticks", VOLUNTEERS[i], rest)
                        } else {
                            format!(
                                "{} {} {} {} {} {}",
                                VOLUNTEERS[i],
                                CALLINGS[i % 3],
                                h.level(),
                                h.gear(i),
                                h.renown,
                                u64::from(h.purse) + w.board.wages[i]
                            )
                        },
                    );
                }
                lines.push("Gear costs 4 on return 2.".into());
                lines.push("Rare gear adds 1 skill.".into());
            }
            if m.ledger {
                let board = &w.board;
                let a = &g.city.world.associations;
                lines = vec![
                    format!(
                        "Merchants {}   Artisans {}",
                        a.guild_fund(),
                        a.artisan_fund()
                    ),
                    format!("Hunts {}   Surveys {}", board.hunts, board.surveys),
                    format!("Escorts hired   {}", a.escorts()),
                    format!(
                        "Road cover   {} ticks",
                        board.safe_until.saturating_sub(g.city.world.ticks)
                    ),
                ];
                if let Some(b) = &board.active {
                    lines.push(format!(
                        "{}   4 crowns held",
                        if b.artisan { "Artisans" } else { "Merchants" }
                    ));
                    lines.push(format!(
                        "{} and {}",
                        VOLUNTEERS[b.pair[0] as usize], VOLUNTEERS[b.pair[1] as usize]
                    ));
                    lines.push(if !g.city.passable_trail(&b.route) {
                        "Trail blocked".into()
                    } else if b.returning {
                        "Returning for pay".into()
                    } else if b.pack > 0 {
                        format!("Hunt   {} left", b.pack)
                    } else {
                        "Surveying trail".into()
                    });
                } else if let Some((at, n)) = board.den {
                    lines.push(format!("Pack of {n} at {}, {}", at % SIDE, at / SIDE));
                } else if !w
                    .ruins
                    .iter()
                    .any(|r| r.returned.is_some() && r.former.is_none())
                {
                    lines.push("Complete a site for repeats.".into());
                } else {
                    lines.push("No trail team away".into());
                }
                if let Some(realm) = &g.realm {
                    let book = &realm.book;
                    for member in &book.members {
                        let location =
                            if let Some(l) = book.lines.iter().find(|l| {
                                l.load.as_ref().is_some_and(|x| x.rider == Some(member.id))
                            }) {
                                format!("{} > {}", l.key.from, l.key.to)
                            } else if let Some(at) = member.station(book.tick) {
                                format!("Town {at}")
                            } else {
                                "Going home".into()
                            };
                        lines.push(format!(
                            "{}  {}  {} crowns",
                            member.rider(),
                            location,
                            member.warden.trips * 3
                        ));
                    }
                    let here = book.members[book.active].id;
                    let held = book
                        .lines
                        .iter()
                        .filter(|l| l.key.from == here)
                        .filter_map(|l| l.load.as_ref())
                        .map(|x| x.delay)
                        .max()
                        .unwrap_or(0);
                    if held > 0 {
                        lines[3] = format!("Cart waiting   {held} ticks");
                    }
                } else {
                    lines.push("Link maps for caravan work.".into());
                }
                (
                    "Bounty board",
                    lines,
                    [
                        "Weekly trails cost 4 crowns.",
                        "Caravan guards cost 3 crowns.",
                        "Threats can delay carts.",
                        "Clear trails cover 7 days.",
                    ],
                )
            } else {
                (
                    if m.roster {
                        "Volunteers"
                    } else {
                        "Frontier journal"
                    },
                    lines,
                    [
                        "Keep rescue trails open.",
                        match w.rescue {
                            Rescue::Guild => "Guild decides on a retry.",
                            Rescue::Recall => "Recall ends work after aid.",
                            Rescue::Retry => "Retry once after aid.",
                        },
                        "Recall spends pay on relief.",
                        "Threats apply citywide.",
                    ],
                )
            }
        }
        Tab::Expedition => {
            for &(a, label) in EXPEDITION_ACTIONS {
                if !g.city.show_expedition_action(a) {
                    continue;
                }
                let cost;
                let label = if a == ExpeditionAction::Sponsor {
                    cost = format!("Sponsor   {} crowns", g.city.sponsorship_cost());
                    &cost
                } else {
                    label
                };
                tool(label, Party(a), !m.look && a == m.party);
            }
            if g.city.party_at().is_some() {
                tool("Follow party", Watch, g.follow == Some(Focus::Party));
            }
            tool(
                if g.city.threats_enabled() {
                    "Threats   ON"
                } else {
                    "Threats   OFF"
                },
                Order(DefenseAction::Threats),
                g.city.threats_enabled(),
            );
            (
                "Expedition log",
                if g.city.explored().is_empty() && g.city.breach_at().is_none() {
                    vec![
                        "Underground expedition".into(),
                        "1. Exit and open Land.".into(),
                        "2. Build Mine stairs.".into(),
                        "3. Survey the stair here.".into(),
                        "4. Dig to the marker.".into(),
                        "5. Run time before sponsoring.".into(),
                    ]
                } else {
                    g.city.expedition_info(id)
                },
                if m.party == ExpeditionAction::Beneficiary && !m.look {
                    [
                        "Click an enrolled home to name",
                        "a resident as heir. Click again",
                        "to restore Nia. Choose before",
                        "sending the party.",
                    ]
                } else if g.city.breach_at().is_none() {
                    [
                        "Prefer surface exploration?",
                        "Choose Frontiers above.",
                        "Scout near a road for 40 crowns.",
                        "No mine or monster attacks needed.",
                    ]
                } else {
                    [
                        "20 supplies + 40 first purse.",
                        "Study healing before danger.",
                        "Revive at camp before expiry.",
                        "Purse passes once to the heir.",
                    ]
                },
            )
        }
        Tab::Defense => {
            for &(a, label) in DEFENSE_ACTIONS {
                let label = if a == DefenseAction::Threats {
                    if g.city.threats_enabled() {
                        "Threats   ON"
                    } else {
                        "Threats   OFF"
                    }
                } else {
                    label
                };
                tool(
                    label,
                    Order(a),
                    if a == DefenseAction::Threats {
                        g.city.threats_enabled()
                    } else {
                        !m.look && a == m.defense
                    },
                );
            }
            (
                "Command post",
                g.city.defense_info(),
                [
                    "Staffed castles choose routes.",
                    "Threats off runs a peaceful drill.",
                    "Keep the refuge route open.",
                    "Stand down releases residents.",
                ],
            )
        }
    };
    c.button([26., 570., 197., 36.], "Inspect", Breach(Look), m.look);
    c.text(942., 99., 2, title, GOLD);
    let position = g.selected.map_or("Overview".into(), |i| {
        format!("Tile {}, {}", i % SIDE, i % PLANE / SIDE)
    });
    c.text(
        942.,
        131.,
        0,
        &format!("{}     /     Day {}", position, g.city.day()),
        SOFT,
    );
    for (i, s) in lines.iter().take(13).enumerate() {
        let evidence = g.training.number == 7
            && tab == Tab::Frontiers
            && (s.contains("Risk")
                || s.contains("guards")
                || s.contains("research")
                || s.starts_with("Searching")
                || s.starts_with("Returning"));
        c.text(
            942.,
            162. + 23. * i as f32,
            0,
            s,
            if evidence { GOLD } else { WHITE },
        );
    }
    for (i, s) in tips.iter().enumerate() {
        c.text(942., 492. + 27. * i as f32, 0, s, SOFT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn empty() -> Meadow {
        let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
        Meadow::new(&t)
    }
    #[test]
    fn scouting_opens_a_physical_site() {
        let mut g = empty();
        let a = tile(44, 48).unwrap();
        g.city.edit(a, a + 12, Road);
        g.act(Breach(Toggle));
        g.act(Breach(Page(Tab::Frontiers)));
        g.act(Breach(Allies));
        g.act(Breach(NextAlly));
        assert!(!panel::draw(&mut g).is_empty());
        g.act(Breach(Allies));
        g.act(Breach(Forces));
        g.act(Breach(Accords));
        assert!(!panel::draw(&mut g).is_empty());
        g.act(Breach(Accords));
        g.act(Breach(Recruit(Muster::Budget)));
        g.act(Breach(Recruit(Muster::Contest)));
        assert!(g.city.world.wilds.militia.contest);
        assert!(g.city.world.wilds.militia.cap() == 3 && !panel::draw(&mut g).is_empty());
        g.act(Breach(Forces));
        g.act(Breach(Routes));
        g.act(Breach(Insurance));
        g.act(Breach(Joint));
        assert!(
            g.city.world.wilds.board.insure
                && g.city.world.wilds.board.joint
                && !panel::draw(&mut g).is_empty()
        );
        g.act(Breach(Routes));
        g.act(Breach(Bounties));
        assert!(
            g.city.world.wilds.board.enabled && g.breach.ledger && !panel::draw(&mut g).is_empty()
        );
        g.act(Breach(Aid));
        assert_eq!(g.city.world.wilds.rescue, Rescue::Recall);
        g.act(Breach(Contracts));
        assert!(g.city.world.wilds.contracts);
        g.act(Breach(Roster));
        assert!(g.breach.roster && !panel::draw(&mut g).is_empty());
        let cash = g.city.world.finance.cash;
        let before = view::buildings(&g).0.len();
        g.act(Breach(Scout));
        assert_eq!(g.city.world.wilds.ruins.len(), 1);
        assert_eq!(g.selected, Some(g.city.world.wilds.ruins[0].at));
        assert_eq!(cash - g.city.world.finance.cash, 40);
        assert!(view::buildings(&g).0.len() > before);
        assert!(!panel::draw(&mut g).is_empty());
    }
    #[test]
    fn castle_on_player_map() {
        for &(kind, _) in CASTLES {
            let mut g = empty();
            let a = tile(48, 48).unwrap();
            g.act(Button::Tool(Homes));
            g.commit(a - 3 * SIDE - 3, a + 3 * SIDE + 3);
            let paint = g.city.world.clone();
            g.act(Button::Estate(kind));
            g.commit(a, a + SIDE);
            assert_eq!(g.city.estate_at(a), Some(a));
            assert_eq!(g.city.world.castle.estates.len(), 1);
            g.act(Button::Undo);
            assert_eq!(g.city.world, paint);
            g.act(Button::Redo);
            assert_eq!(g.city.estate_at(a), Some(a));
            g.act(Button::Tool(Erase));
            g.commit(a + 1, a + 1);
            assert!(g.city.world.castle.estates.is_empty());
            g.act(Button::Undo);
            assert_eq!(g.city.estate_at(a), Some(a));
            assert!(g.estate.is_none() && g.breach.tab.is_none() && !g.in_district);
        }
    }
    #[test]
    fn observe_a_patrol_without_changing_the_city() {
        let mut g = empty();
        g.capture("breach_castle");
        let root = tile(40, 48).unwrap();
        g.selected = Some(root);
        panel::draw(&mut g);
        let focus = Focus::Patrol(root);
        assert!(g
            .buttons
            .iter()
            .any(|(_, cmd)| *cmd == Button::Follow(focus)));
        let mut off = g.city.clone();
        g.act(Button::Follow(focus));
        g.act(Button::Play);
        for _ in 0..8 {
            g.tick(1.);
            off.step();
        }
        assert!(g.follow == Some(focus));
        assert_eq!(g.city.world, off.world);
        g.act(Button::Tool(Erase));
        g.commit(root, root);
        assert!(g.follow.is_none() && g.city.estate_at(root).is_none());
    }
    #[test]
    fn camera_and_construction_during_a_breach() {
        for threats in [true, false] {
            let mut g = empty();
            g.city = breach_town(threats).unwrap();
            g.act(Breach(Page(Tab::Expedition)));
            g.act(Breach(Watch));
            g.act(Button::Play);
            for _ in 0..6 {
                g.tick(1.);
            }
            assert_eq!(g.city.party_state(), "Encounter");
            assert_eq!(g.layer, 1);
            let mut off = empty();
            off.city = City::new(g.city.world.seed, g.city.capacity);
            off.city.restore(&g.city.encode().unwrap()).unwrap();
            off.act(Button::Level(0));
            off.act(Button::Turn(1));
            off.act(Button::Speed);
            for city in [&mut g, &mut off] {
                city.act(Button::Level(0));
                city.act(Button::Tool(Road));
                city.commit(20, 26);
            }
            g.act(Breach(Page(Tab::Expedition)));
            g.act(Breach(Watch));
            for _ in 0..12 {
                for _ in 0..4 {
                    g.tick(1.);
                }
                off.tick(1.);
                assert_eq!(g.city.world, off.city.world);
            }
            assert!(g.city.world.lots.contains_key(&26));
            assert_eq!(g.city.party_state(), "Home");
        }
    }
}
