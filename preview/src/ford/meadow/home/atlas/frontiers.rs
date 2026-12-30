use super::*;
impl Meadow {
    pub(super) fn frontier_draw(&self, c: &mut Canvas<Action>, w: &Realm) {
        let m = &w.book.members[w.book.active];
        let f = &m.frontier;
        let btn = |c: &mut Canvas<Action>, r, label: &str, op| {
            c.button(
                r,
                label,
                RealmOp(op),
                self.menu.focus == Some(c.buttons.len()),
            );
        };
        c.panel([53., 36., 1174., 649.], [0.012, 0.048, 0.053]);
        if self.menu.planning_open {
            c.text(86., 60., 3, "Town planning", GOLD);
            use observer_sim::meadow::connected::Specialty;
            let market = self.city.world.finance.market.as_ref();
            btn(
                c,
                [900., 55., 280., 42.],
                if market.is_some() {
                    "Markets / On"
                } else {
                    "Markets / Off"
                },
                Markets,
            );
            let (adults, idle) = self.city.labour();
            c.text(
                86.,
                133.,
                1,
                &format!(
                    "Population {}    Adults {}    No formal job {}",
                    self.city.total.people, adults, idle
                ),
                WHITE,
            );
            btn(
                c,
                [86., 185., 320., 42.],
                if f.plan.growth {
                    "Town growth / On"
                } else {
                    "Town growth / Off"
                },
                GrowTown,
            );
            c.text(
                430.,
                197.,
                0,
                "Weekly roadside zoning / 12 per home, 24 per business / Keep 500",
                SOFT,
            );
            c.text(86., 250., 0, &f.plan.note, GOLD);
            btn(
                c,
                [86., 292., 320., 42.],
                if f.plan.dividend {
                    "Surplus aid / On"
                } else {
                    "Surplus aid / Off"
                },
                Dividend,
            );
            c.text(
                430.,
                305.,
                0,
                "Up to 80% of surplus / Food and job gaps before crew tax rebates",
                SOFT,
            );
            c.text(
                86.,
                356.,
                0,
                &format!(
                    "Aid {} / {} homes  Rebates {}  Cash {}  Net {:+}  Trend {:+}",
                    f.plan.paid,
                    f.plan.assisted,
                    f.plan.rebates,
                    self.city.world.finance.cash,
                    self.city.world.finance.net,
                    f.plan.cash_trend()
                ),
                GOLD,
            );
            btn(
                c,
                [86., 412., 320., 42.],
                &format!("Focus / {}", f.plan.specialty.name()),
                Specialize,
            );
            let focus = if market.is_none() {
                f.plan.specialty.details()
            } else {
                match f.plan.specialty {
                    Specialty::Mixed => {
                        "Balanced orders / 2 tools per works / Equip one farm for 4 grain"
                    }
                    Specialty::Grain => {
                        "More farm orders / Import tools for up to 4 farms at 8 grain each"
                    }
                    Specialty::Tools => {
                        "More craft orders / 1 grain per shift / Local parts add 2 tools"
                    }
                }
            };
            c.text(430., 426., 0, focus, SOFT);
            c.text(
                86.,
                479.,
                0,
                &format!(
                    "Staffed farms {}    Industry {}    Spare tools {}    Market grain {}",
                    self.city.total.staffed[0],
                    self.city.total.staffed[2],
                    self.city.world.economy.spares,
                    Realm::available(&self.city)
                ),
                GOLD,
            );
            let line=match market{
                Some(m) if m.focus!=f.plan.specialty=>"New focus starts on the next tick. Production updates daily.".to_owned(),
                Some(m) if m.focus==Specialty::Tools=>{
                    let [shifts,grain,parts,made]=m.mill;
                    let hint=if shifts==0{"Connect staffed works to the cart market"}
                        else if self.city.world.economy.spares>=995{"Export spare tools"}
                        else if grain<shifts{"Import grain above household needs"}
                        else if parts==0{"Connect matching extractors for extra output"}
                        else{"Supply farms through Trade"};
                    format!("Last day   Shifts {grain}/{shifts}   Parts {parts}   Tools +{made}   /   {hint}")
                }
                Some(m)=>format!("Last orders   Farms {}   Shops {}   Industry {}   /   Each equipped farm uses one tool daily",m.bids[0],m.bids[1],m.bids[2]),
                None=>"Each equipped farm consumes one tool per day. Arrange supplies in World Atlas > Trade.".to_owned()
            };
            c.text(86., 526., 0, &line, WHITE);
            btn(
                c,
                [86., 565., 320., 42.],
                if self.city.world.enterprises.hiring {
                    "Hiring / Crews"
                } else {
                    "Hiring / Single"
                },
                Crews,
            );
            c.text(
                430.,
                578.,
                0,
                &format!(
                    "Open firm jobs {}    Last payroll {} crowns",
                    self.city.vacancies().values().sum::<u32>(),
                    self.city.world.finance.wages
                ),
                GOLD,
            );
            c.text(
                86.,
                628.,
                0,
                "Crews grow with demand and cash. Inspect firms under Enterprises.",
                SOFT,
            );
            btn(c, [900., 606., 280., 42.], "Living Frontiers", Frontiers);
            return;
        }
        c.text(86., 60., 3, "Living Frontiers", GOLD);
        btn(c, [965., 58., 224., 42.], "Town planning", Planning);
        c.text(
            748.,
            76.,
            1,
            &format!("Map {} / Day {}", m.id, 1 + w.book.tick / DAY),
            WHITE,
        );
        c.text(86., 133., 1, "Households", GOLD);
        btn(
            c,
            [242., 115., 230., 40.],
            if f.auto_homes {
                "Auto homes / On"
            } else {
                "Auto homes / Off"
            },
            AutoHomes,
        );
        if f.auto_homes {
            c.text(
                86.,
                595.,
                0,
                if f.housing_note.is_empty() {
                    "Daily review / 12 crowns per home"
                } else {
                    &f.housing_note
                },
                SOFT,
            );
        }
        btn(
            c,
            [86., 173., 386., 42.],
            if f.migration {
                "Stop new migrations"
            } else {
                "Allow migration"
            },
            Migration,
        );
        c.text(
            86.,
            236.,
            0,
            "Enable on both maps. Open borders and link",
            WHITE,
        );
        c.text(
            86.,
            262.,
            0,
            "each customs gate to its east exit by road.",
            WHITE,
        );
        c.text(
            86.,
            301.,
            0,
            &format!(
                "Waiting families {}   /   Arrivals {}   /   Left {}",
                self.city.world.society.waiting_families(),
                f.arrived,
                f.left
            ),
            SOFT,
        );
        let journey = w
            .book
            .journeys
            .iter()
            .find(|j| j.from == m.id || j.to == m.id);
        let msg = journey.map_or_else(
            || f.note.clone(),
            |j| {
                format!(
                    "{} to {}   /   {} people   /   {}",
                    j.from,
                    j.to,
                    j.roots().len(),
                    if j.held {
                        "Route closed".into()
                    } else {
                        format!("{} ticks left", 720 - j.elapsed)
                    }
                )
            },
        );
        c.text(86., 336., 0, &msg, GOLD);
        if f.settlers.is_empty() && journey.is_none() {
            c.text(86., 385., 1, "How families move", GOLD);
            for (i, row) in [
                "Displaced families seek a settled partner",
                "once per world day. A crossing takes one day.",
                "Zone homes at their destination.",
                "Weekly volunteers seek work and spare rooms.",
            ]
            .iter()
            .enumerate()
            {
                c.text(86., 427. + i as f32 * 30., 0, row, SOFT);
            }
        }
        if !f.settlers.is_empty() {
            c.text(86., 382., 1, "Latest arrivals", GOLD);
            for (i, id) in f.settlers.iter().enumerate() {
                let home = self
                    .city
                    .world
                    .economy
                    .residents
                    .iter()
                    .find(|(rid, _)| w.citizen(&self.city, w.book.active, **rid) == Some(*id))
                    .map(|(_, r)| format!("Home {}", r.home))
                    .unwrap_or("Away or waiting".into());
                let kin = w
                    .book
                    .descent
                    .iter()
                    .find(|(p, _)| p == id)
                    .map_or(String::new(), |(_, p)| {
                        format!("   Kin #{} + #{}", p[0].person, p[1].person)
                    });
                c.text(
                    86.,
                    416. + i as f32 * 23.,
                    0,
                    &format!("Map {}   /   #{}   /   {}{}", id.map, id.person, home, kin),
                    WHITE,
                );
            }
        }
        c.text(575., 133., 1, "Frontier territory", GOLD);
        btn(
            c,
            [86., 549., 386., 38.],
            if f.voluntary {
                "Voluntary moves / On"
            } else {
                "Voluntary moves / Off"
            },
            Opportunity,
        );
        let site = f.site();
        if !f.sites.is_empty() {
            btn(
                c,
                [550., 64., 179., 40.],
                "New territory",
                Land(Policy::NewSite),
            );
            if f.sites.len() > 1 {
                btn(
                    c,
                    [762., 117., 386., 39.],
                    &format!(
                        "Site {} of {}    /    Next territory",
                        f.selected + 1,
                        f.sites.len()
                    ),
                    Land(Policy::Next),
                );
            }
        }
        if site.is_none_or(|s| s.owner.is_none()) {
            btn(
                c,
                [575., 173., 255., 40.],
                if site.is_some() {
                    "Next site"
                } else {
                    "Find clear land"
                },
                Land(Policy::Find),
            );
        }
        if let Some(s) = site {
            btn(c, [850., 173., 300., 40.], "View boundary", Look);
            c.text(
                575.,
                230.,
                0,
                &format!(
                    "{}   /   East {}   South {}   /   {} x 5",
                    s.status(),
                    s.anchor % SIDE,
                    s.anchor / SIDE,
                    15 * (1 + s.extra.len())
                ),
                WHITE,
            );
            if self
                .city
                .world
                .finance
                .councils
                .iter()
                .any(|v| v.anchor == s.anchor && v.independent.is_none())
            {
                btn(
                    c,
                    [850., 268., 300., 40.],
                    if s.expand {
                        "Growth / On"
                    } else {
                        "Growth / Off"
                    },
                    Land(Policy::Expand),
                );
            }
            if s.survey == 0 {
                btn(
                    c,
                    [575., 268., 255., 40.],
                    "Send surveyor",
                    Land(Policy::Survey),
                );
                c.text(
                    575.,
                    330.,
                    0,
                    "Quarter day   /   Requires residents and road access",
                    SOFT,
                );
            } else if s.survey < 181 {
                c.text(
                    575.,
                    280.,
                    0,
                    &format!(
                        "Survey {} / 180   {}",
                        s.survey - 1,
                        if s.access(&self.city) {
                            "Resume time to continue"
                        } else {
                            "Restore access road"
                        }
                    ),
                    GOLD,
                );
            } else if s.owner.is_none() {
                btn(
                    c,
                    [575., 268., 255., 40.],
                    "Claim for 120",
                    Land(Policy::Claim),
                );
            } else {
                c.text(
                    575.,
                    188.,
                    0,
                    &format!(
                        "Map {}   /   Claim day {}",
                        m.id,
                        1 + s.claimed.unwrap_or_default() / DAY
                    ),
                    WHITE,
                );
                if s.zoned.is_none() {
                    btn(
                        c,
                        [575., 268., 255., 40.],
                        if s.outpost.is_some() {
                            "Abandon post"
                        } else {
                            "Release claim"
                        },
                        Land(Policy::Release),
                    );
                } else {
                    c.text(
                        575.,
                        280.,
                        1,
                        &format!("{} residents", s.population(&self.city)),
                        WHITE,
                    );
                }
                if s.outpost.is_some() && s.zoned.is_none() {
                    btn(
                        c,
                        [850., 268., 300., 40.],
                        if s.charter {
                            "Pause settlement"
                        } else {
                            "Allow village   30"
                        },
                        Land(Policy::Charter),
                    );
                    c.text(
                        575.,
                        395.,
                        0,
                        "Needs 18 residents or housing pressure.",
                        WHITE,
                    );
                }
                if let Some(day) = s.founded {
                    c.text(
                        575.,
                        363.,
                        0,
                        &format!(
                            "Founded day {}   /   {} pioneers   /   First: Map {} #{}",
                            1 + day / DAY,
                            s.founders.len(),
                            s.founders[0].map,
                            s.founders[0].person
                        ),
                        GOLD,
                    );
                } else {
                    c.text(575., 363., 0, &s.reason, GOLD);
                }
                if s.outpost.is_none() {
                    btn(
                        c,
                        [850., 268., 300., 40.],
                        "Build outpost   180",
                        Land(Policy::Outpost),
                    );
                }
                c.text(
                    575.,
                    327.,
                    0,
                    if s.outpost.is_some() && !s.supplied {
                        "Supply interrupted. Check funds and road access."
                    } else if s.founded.is_some() && !s.reason.is_empty() {
                        &s.reason
                    } else {
                        "Upkeep   2 crowns per day   /   Needs road access"
                    },
                    SOFT,
                );
            }
        } else {
            c.text(
                575.,
                237.,
                0,
                "Extend a road beyond town to open new sites.",
                SOFT,
            );
        }
        if let Some(v) = self
            .city
            .world
            .finance
            .councils
            .iter()
            .find(|v| site.is_some_and(|s| s.anchor == v.anchor))
        {
            let office = if let Some(id) = v.governor {
                let p = self.city.world.society.passport(w.book.world_id, m.id, id);
                format!("Governor   Map {} #{}", p.map, p.person)
            } else if v.delegated {
                "Vacant office".into()
            } else {
                "Direct rule".into()
            };
            c.text(575., 404., 1, &office, GOLD);
            c.text(
                575.,
                440.,
                0,
                &format!(
                    "Tax {}%    Funds {}    Last revenue {}    Aid {}",
                    v.tax, v.cash, v.revenue, v.aid
                ),
                WHITE,
            );
            if let Some(t) = v.independent {
                c.text(
                    575.,
                    482.,
                    1,
                    &format!("Independent since day {}", 1 + t / DAY),
                    GOLD,
                );
                c.text(575., 522., 0, &v.decision, SOFT);
                btn(
                    c,
                    [575., 555., 280., 40.],
                    if v.pact {
                        "End aid pact"
                    } else {
                        "Offer aid pact"
                    },
                    Land(Policy::Pact),
                );
                c.text(
                    870.,
                    566.,
                    0,
                    &format!(
                        "Term day {} / Aid {:+}",
                        1 + w.book.tick.saturating_sub(v.term) / DAY,
                        v.transfer
                    ),
                    WHITE,
                );
            } else {
                btn(
                    c,
                    [575., 477., 260., 40.],
                    if v.delegated {
                        "Recall governor"
                    } else {
                        "Appoint governor"
                    },
                    Land(Policy::Delegate),
                );
                btn(
                    c,
                    [850., 477., 300., 40.],
                    "Grant 50 crowns",
                    Land(Policy::Grant),
                );
                if v.delegated {
                    btn(
                        c,
                        [575., 529., 260., 40.],
                        "Independence",
                        Land(Policy::Freedom),
                    );
                    c.text(850., 540., 0, "Needs 14 crowns in reserve", SOFT);
                } else {
                    btn(
                        c,
                        [575., 529., 260., 40.],
                        "Change tax +5%",
                        Land(Policy::Tax),
                    );
                    c.text(850., 540., 0, "Cycles from 0% to 30%", SOFT);
                }
                c.text(
                    575.,
                    582.,
                    0,
                    "The village keeps half of each local tax payment.",
                    SOFT,
                );
            }
        }
        c.text(86., 625., 0, &self.menu.note, GOLD);
        c.button(
            [963., 609., 201., 42.],
            "World Atlas",
            Back,
            self.menu.focus == Some(c.buttons.len()),
        );
    }
}
