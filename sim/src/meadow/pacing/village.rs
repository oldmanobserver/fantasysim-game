//! Describe activity observed in the settlement. These labels grant no permissions.
use super::super::*;
fn stage(homes: u32, shops: u32, public: usize, linked: bool) -> &'static str {
    match (homes, shops, public, linked) {
        (0, _, _, _) => "Camp",
        (_, 2.., 3.., true) => "Regional center",
        (_, 1.., 2.., _) => "Town",
        (_, 1.., _, _) | (_, _, 1.., _) => "Village",
        _ => "Hamlet",
    }
}
impl City {
    pub fn village_report(&self) -> Vec<String> {
        let h = self.total.households;
        let shops = self.total.staffed[1];
        let institutions = self
            .world
            .services
            .sites
            .values()
            .filter(|s| s.served > 0)
            .count()
            + (self.total.staffed[3] + self.total.staffed[4]) as usize;
        let linked = (0..3).any(|i| self.export_interest(i));
        let name = stage(h, shops, institutions, linked);
        let lines = vec![
            format!("{name} / {h} households / {shops} staffed shops"),
            format!(
                "{institutions} active institutions / {} connected districts / {}",
                self.districts.len(),
                if linked {
                    "recent export"
                } else {
                    "local trade"
                }
            ),
        ];
        lines
    }
}
#[test]
fn phase405_activity_defines_profile() {
    assert_ne!(stage(10, 0, 0, false), stage(10, 1, 0, false));
    assert_eq!(stage(10, 2, 3, true), "Regional center");
    assert_eq!(stage(0, 0, 0, false), "Camp");
}
