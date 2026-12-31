use super::*;

impl Meadow {
    pub(super) fn cabinet_draw(&self, c: &mut Canvas<Action>, w: &Realm) {
        let b = &w.book;
        let m = &b.members[b.active];
        let g = &m.government;
        let survey = &g.survey;
        let jade = [0.16, 0.67, 0.52];
        let amber = [0.96, 0.55, 0.21];
        c.panel([53., 36., 1174., 649.], [0.012, 0.048, 0.053]);
        c.text(86., 57., 3, "Council and relations", GOLD);
        c.text(
            86.,
            105.,
            0,
            &format!(
                "Map {}    /    World day {}    /    Heritage   {}",
                m.id,
                b.tick / DAY,
                survey.identity()
            ),
            WHITE,
        );
        c.panel([80., 140., 529., 186.], [0.025, 0.107, 0.115]);
        c.panel([623., 140., 570., 186.], [0.025, 0.107, 0.115]);
        if let Some(p) = g.leader {
            c.text(99., 157., 1, &format!("Governor {}", p.name()), GOLD);
            c.text(
                99.,
                196.,
                0,
                &format!(
                    "{:?}   /   Backs {:?}   /   In office since Day {}",
                    p.temper(),
                    p.ambition(),
                    p.since
                ),
                WHITE,
            );
            c.text(
                99.,
                225.,
                0,
                &format!(
                    "Resident {}   /   Origin Map {}   /   Successions {}",
                    p.identity.person, p.identity.map, g.successions
                ),
                SOFT,
            );
            use observer_sim::meadow::connected::Temper::*;
            c.text(
                99.,
                255.,
                0,
                match p.temper() {
                    Steward => "Reserves another 60 crowns before local grants.",
                    Builder => "Work grants reach firms below 60 crowns.",
                    Envoy => "Builds trust and resolves grievances faster.",
                },
                WHITE,
            );
        } else {
            c.text(99., 157., 1, "Governor seat vacant", GOLD);
            c.text(
                99.,
                196.,
                0,
                if g.enabled {
                    "Requires an available working-age resident."
                } else {
                    "Delegate in Government to start elections."
                },
                WHITE,
            );
        }
        if g.elected.is_some() {
            c.text(
                99.,
                287.,
                0,
                &format!(
                    "Aid offer {} crowns    /    Weekly agreement {}",
                    g.proposal(),
                    b.pact_limit(b.active)
                        .map_or("None".into(), |n| format!("{n} crowns"))
                ),
                GOLD,
            );
        }
        c.text(643., 157., 1, "Faction support", GOLD);
        c.text(
            935.,
            160.,
            0,
            if g.dissent > 0 {
                "Early vote risk"
            } else {
                "Weekly survey"
            },
            if g.dissent > 0 { amber } else { SOFT },
        );
        let total = survey.support.iter().sum::<u32>().max(1);
        for (i, (title, ink)) in [("Care", jade), ("Work", amber), ("Trade", GOLD)]
            .iter()
            .enumerate()
        {
            let y = 196. + i as f32 * 28.;
            let count = survey.support[i];
            c.text(643., y, 0, title, WHITE);
            c.panel([725., y + 3., 305., 10.], [0.01, 0.05, 0.055]);
            if count > 0 {
                c.panel(
                    [725., y + 3., 305. * count as f32 / total as f32, 10.],
                    *ink,
                );
            }
            c.text(1050., y, 0, &format!("{count} votes"), WHITE);
        }
        c.text(
            643.,
            291.,
            0,
            &format!(
                "Guild {}   Forge {}   Grove {}   Hearth {}   Exchange {}",
                survey.guild, survey.forge, survey.grove, survey.hearth, survey.exchange
            ),
            WHITE,
        );
        for (x, title) in [
            (88., "Town"),
            (196., "Governor"),
            (455., "Trust"),
            (630., "Grievance"),
            (793., "Loads"),
            (895., "Relationship"),
        ] {
            c.text(x, 350., 0, title, GOLD);
        }
        for (row, p) in b.members.iter().filter(|p| p.id != m.id).enumerate() {
            let y = 389. + row as f32 * 39.;
            let r = g.relation(p.id);
            if row % 2 == 0 {
                c.panel([80., y - 7., 1113., 30.], [0.018, 0.083, 0.09]);
            }
            c.text(88., y, 0, &format!("Map {}", p.id), WHITE);
            c.text(
                196.,
                y,
                0,
                &p.government.leader.map_or_else(
                    || {
                        if p.government.enabled {
                            "Vacant".into()
                        } else {
                            "Player".into()
                        }
                    },
                    |l| l.name(),
                ),
                WHITE,
            );
            c.text(455., y, 0, &r.trust.to_string(), WHITE);
            c.panel([495., y + 3., 105., 10.], [0.006, 0.026, 0.03]);
            if r.trust > 0 {
                c.panel([495., y + 3., 1.05 * f32::from(r.trust), 10.], jade);
            }
            c.text(
                630.,
                y,
                0,
                &r.grievance.to_string(),
                if r.grievance > 0 { amber } else { WHITE },
            );
            c.text(793., y, 0, &r.deliveries.to_string(), WHITE);
            let (label, color) = if g.sanctions(p.id) {
                ("Sanctions imposed", amber)
            } else if p.government.sanctions(m.id) {
                ("Under sanctions", amber)
            } else if r.regional.active() && r.alliance {
                ("Regional + trade ally", jade)
            } else if r.regional.active() {
                ("Regional ally", jade)
            } else if r.regional.pending {
                ("Alliance vote 1/2", GOLD)
            } else if r.alliance {
                ("Trade alliance", jade)
            } else if g.partner == Some(p.id) {
                ("Relief pact", GOLD)
            } else {
                ("No treaty", SOFT)
            };
            c.text(895., y, 0, label, color);
        }
        c.text(
            86.,
            593.,
            0,
            "Alliance requires two weeks of aid ties, mutual trust of 30 and no grievances.",
            WHITE,
        );
        c.text(
            86.,
            631.,
            0,
            "Sanctions at 3 grievances block new delegated deals. Existing orders continue.",
            SOFT,
        );
        c.button(
            [960., 618., 226., 42.],
            "Government",
            Back,
            self.menu.focus == Some(c.buttons.len()),
        );
    }
}
