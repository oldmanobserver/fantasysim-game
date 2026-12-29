//! Optional authoring tools for the current Free Build world.
use super::super::ui::{Canvas, BG, GOLD, SOFT, WHITE};
use super::*;
use creator::Action as Edit;
use std::io::Read;
use Button::Studio;
use Command::*;
use Edit::*;

#[derive(Default)]
pub(super) struct Menu {
    pub(super) page: u8,
    pub(super) tool: Option<Edit>,
    pub(super) draft: Option<City>,
    export: Option<book::Export>,
    incoming: Option<PathBuf>,
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Command {
    Toggle,
    Page(u8),
    Apply(Edit),
    Test,
    Advance(u64),
    Publish,
    Import,
    Restore,
    Book(u64),
    Cancel,
}

const WORLD: &str = "AlderVale.foworld";
const ACCOUNT: &str = "Chronicle.html";
fn output(name: &str, data: &[u8]) -> Result<String, String> {
    exchange::publish_file(&directory(), name, data)?;
    Ok(format!("Saved {name} in the Meadow-v16 folder."))
}
impl Meadow {
    pub(super) fn offer_package(&mut self, path: &std::path::Path) {
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("foworld"))
        {
            self.studio_action(Page(2));
            self.studio.incoming = Some(path.into());
            self.message = "Dropped world ready. Choose Open copy to validate it.".into();
        }
    }
    fn open_copy(&mut self) -> Result<String, String> {
        if self.studio.draft.is_some() {
            return Err("Return to the draft before opening a world.".into());
        }
        let path = self
            .studio
            .incoming
            .clone()
            .unwrap_or_else(|| directory().join(WORLD));
        let mut data = Vec::new();
        fs::File::open(path)
            .and_then(|f| f.take(64_008_205).read_to_end(&mut data))
            .map_err(|_| "Drop a .foworld file or publish a world first.")?;
        let mut copy = City::new(self.city.world.seed, self.city.capacity);
        copy.civic = self.city.civic;
        let info = copy.import_package(&data)?;
        self.city
            .save_verified(&directory().join("before-import"))?;
        self.city = copy;
        self.studio.incoming = None;
        self.studio.export = None;
        self.clock = 0.;
        self.selected = None;
        self.refresh();
        Ok(info)
    }
    pub(super) fn studio_action(&mut self, cmd: Command) {
        self.history = Default::default();
        self.breach = Default::default();
        self.lantern = Default::default();
        self.estate = None;
        self.follow = None;
        self.build = None;
        self.tool = Inspect;
        self.studio.tool = None;
        self.hud = true;
        self.mark = true;
        self.message.clear();
        match cmd {
            Toggle => {
                self.studio.page = u8::from(self.studio.page == 0);
                if self.studio.page != 0 {
                    self.paused = true
                }
            }
            Page(i) => {
                self.studio.page = i;
                self.paused = true
            }
            Apply(action @ (Ferry | Village | CopyRoad | Stamp | Banks)) => {
                self.studio.tool = Some(action);
                self.message = match action {
                    Ferry => "Click open land for two riverside communities (17 x 3).",
                    Village => "Click open land to start a village (7 x 4).",
                    CopyRoad => "Drag across up to 128 road cells.",
                    Stamp => "Click to reuse the copied roads.",
                    _ => "Drag from one bank road to the other.",
                }
                .into();
            }
            Apply(action) => {
                self.studio.tool = Some(action);
                self.studio_commit(0, 0);
            }
            Advance(n) => {
                self.paused = true;
                self.city.project(n, None);
                self.message = format!("Day {}   /   Street time held", self.city.day())
            }
            Test => {
                self.paused = true;
                self.clock = 0.;
                self.selected = None;
                self.studio.export = None;
                if let Some(original) = self.studio.draft.take() {
                    self.city = original;
                    self.message = "Returned to draft. Test changes discarded.".into();
                } else {
                    let copy = self.city.encode().and_then(|bytes| {
                        let mut test = City::new(self.city.world.seed, self.city.capacity);
                        test.civic = self.city.civic;
                        test.fork(&bytes)?;
                        Ok(test)
                    });
                    match copy {
                        Ok(c) => {
                            self.studio.draft = Some(std::mem::replace(&mut self.city, c));
                            self.message =
                                "Test branch. J then Return to draft discards edits.".into()
                        }
                        Err(e) => self.message = e,
                    }
                }
                self.refresh()
            }
            Publish => {
                self.message = self
                    .city
                    .package()
                    .and_then(|data| output(WORLD, &data))
                    .unwrap_or_else(|e| e)
            }
            Restore => {
                if self.studio.draft.is_some() {
                    self.message = "Return to your draft first.".into();
                    return;
                }
                self.message = match self.city.load_verified(&directory().join("before-import")) {
                    Ok(_) => {
                        self.paused = true;
                        self.clock = 0.;
                        self.selected = None;
                        self.studio.export = None;
                        self.refresh();
                        "Restored the world from before import.".into()
                    }
                    Err(e) => e,
                }
            }
            Import => {
                self.paused = true;
                self.message = self.open_copy().unwrap_or_else(|e| e)
            }
            Book(days) => self.studio.export = Some(book::Export::new(&self.city, days)),
            Cancel => {
                self.studio.export = None;
                self.message = "Export canceled. The previous book is intact.".into()
            }
        }
    }
    pub(super) fn studio_commit(&mut self, a: Id, b: Id) {
        self.hud = true;
        if let Some(edit) = self.studio.tool {
            match self.city.author(edit, a, b) {
                Ok(msg) => {
                    self.message = msg.into();
                    self.studio.tool = None;
                    if matches!(edit, Ferry | Village) {
                        self.paused = false;
                        self.selected = Some(a);
                        self.message =
                            "Settling in. Wait for both banks to fill before starting.".into();
                        if edit == Village {
                            self.message = "Village started. Watch households arrive.".into()
                        }
                    }
                    self.refresh()
                }
                Err(e) => self.message = e,
            }
        }
    }
    pub(super) fn studio_tick(&mut self) {
        if let Some(job) = &mut self.studio.export {
            self.hud = true;
            if job.step() {
                self.message = self
                    .studio
                    .export
                    .take()
                    .unwrap()
                    .finish()
                    .and_then(|data| output(ACCOUNT, &data))
                    .unwrap_or_else(|e| e)
            }
        }
    }
    pub(super) fn capture_studio(&mut self, name: &str) {
        self.city = City::new(self.city.world.seed, self.city.capacity);
        self.camera = home();
        self.flight = Default::default();
        self.layer = 0;
        self.camera.target = point(tile(46, 49).unwrap());
        self.zoom = 39.;
        self.camera.radius = self.zoom;
        self.studio_action(Page(1));
        self.studio_action(Apply(Ferry));
        let a = tile(38, 48).unwrap();
        self.studio_commit(a, a);
        if name == "creator_quay" {
            for (x, z, u, v, k) in [
                (48, 42, 48, 47, Stone),
                (49, 45, 55, 47, Commerce),
                (49, 42, 55, 42, Stone),
                (49, 43, 55, 44, Homes),
                (43, 43, 47, 43, Stone),
                (43, 44, 47, 45, Homes),
            ] {
                self.city.edit(tile(x, z).unwrap(), tile(u, v).unwrap(), k);
            }
        }
        for _ in 0..40 {
            self.city.step();
        }
        self.studio_action(Apply(Start));
        if name != "creator_quay" {
            self.studio_action(Advance(89));
        }
        self.message.clear();
        if name == "creator_quay" {
            self.studio.page = 0;
            self.access.immersive = true;
            self.selected = None;
            self.hover = None;
            self.camera.target = point(tile(46, 48).unwrap()) + V::Y * 0.89;
            self.camera.yaw = -0.865;
            self.camera.radius = 7.4;
            self.camera.pitch = 0.315;
            self.zoom = self.camera.radius;
        }
        if name == "creator_access" {
            self.studio.page = 0;
            self.access.help = true;
            self.access.gray = true
        }
        if name == "creator_share" {
            self.studio_action(Page(2))
        }
        self.refresh()
    }
}
pub(super) fn controls(c: &mut Canvas<Button>, g: &Meadow) {
    let m = &g.studio;
    for (i, (text, cmd)) in [
        ("J   Exit", Toggle),
        ("The Last Ferry", Page(1)),
        ("Share and export", Page(2)),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            [248. + i as f32 * 221., 164., 216., 33.],
            text,
            Studio(cmd),
            i == m.page as usize,
        );
    }
    for rect in [[16., 82., 206., 539.], [925., 82., 339., 539.]] {
        c.panel(rect, BG);
        c.buttons.push((rect, Button::Ignore));
    }
    c.text(
        28.,
        100.,
        0,
        if m.draft.is_some() {
            "TEST BRANCH"
        } else {
            "WORLD EDITOR"
        },
        GOLD,
    );
    let list = if m.page == 1 {
        vec![
            ("Village", Apply(Village)),
            ("Ferry towns", Apply(Ferry)),
            ("Copy roads", Apply(CopyRoad)),
            ("Stamp roads", Apply(Stamp)),
            ("Set banks", Apply(Banks)),
            ("Food target", Apply(Threshold)),
            ("Hold duration", Apply(Duration)),
            ("Link title to start", Apply(Cycle)),
            ("Start rule", Apply(Start)),
            ("Stop rule", Apply(Stop)),
        ]
    } else {
        vec![
            ("Publish locally", Publish),
            ("Open copy", Import),
            ("Before import", Restore),
            ("Book   1 year", Book(365)),
            ("Book   10 years", Book(3650)),
            ("Book   full", Book(u64::MAX)),
            ("Cancel export", Cancel),
        ]
    };
    for (i, (text, cmd)) in list.into_iter().enumerate() {
        c.button(
            [26., 130. + i as f32 * 42., 186., 36.],
            text,
            Studio(cmd),
            m.tool.is_some_and(|a| cmd == Apply(a)),
        );
    }
    c.button(
        [26., 565., 186., 41.],
        if m.draft.is_some() {
            "Return to draft"
        } else {
            "Test a copy"
        },
        Studio(Test),
        m.draft.is_some(),
    );
    if m.page == 1 {
        c.text(940., 99., 2, "THE LAST FERRY", GOLD);
        c.panel([248., 204., 658., 47.], BG);
        c.buttons.push(([248., 204., 658., 47.], Button::Ignore));
        for (i, (label, a)) in [
            ("1   Supply", Threshold),
            ("2   Timer", Duration),
            ("3   Title link", Cycle),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 256. + i as f32 * 224.;
            c.button([x, 210., 191., 35.], label, Studio(Apply(a)), false);
            if i < 2 {
                c.text(x + 199., 217., 2, ">", GOLD)
            }
        }
        for (i, s) in g.city.creator_lines().iter().enumerate() {
            c.text(940., 134. + i as f32 * 24., 0, s, WHITE)
        }
        for (i, (text, cmd)) in [
            ("Sailing", Apply(Sail)),
            ("Food +7d", Apply(Buy)),
            ("Day +1", Advance(1)),
            ("Days +89", Advance(89)),
        ]
        .into_iter()
        .enumerate()
        {
            c.button(
                [
                    940. + (i % 2) as f32 * 157.,
                    454. + (i / 2) as f32 * 46.,
                    150.,
                    40.,
                ],
                text,
                Studio(cmd),
                false,
            );
        }
        c.text(940., 560., 0, "Ledger jumps hold streets still.", SOFT);
        c.text(940., 585., 0, "Resume to grow the two towns.", SOFT);
    } else {
        c.text(940., 100., 2, "LOCAL EXCHANGE", GOLD);
        for (i, s) in [
            "World   AlderVale.foworld",
            "Author   Local Alder Vale creator",
            "Rights   Independent local play",
            &format!("Valley v1   /   {SAVE_FORMAT}"),
            "",
            "Drop a world here, then Open copy.",
            "Your previous map is backed up",
            "in before-import. No shared writes.",
            "",
            "Chronicle.html   /   Illustrated book",
            "Open in a browser to play or print.",
            "Each export replaces its own file.",
            "",
            "%LOCALAPPDATA%",
            "FantasyObserver / Meadow-v16",
        ]
        .iter()
        .enumerate()
        {
            c.text(940., 142. + i as f32 * 25., 0, s, WHITE)
        }
        c.text(
            940.,
            557.,
            0,
            &m.export
                .as_ref()
                .map_or_else(|| "Ready".into(), book::Export::progress),
            GOLD,
        )
    }
}
#[test]
fn draft_isolation_and_ferry_controls() {
    let t=serde_json::from_str(r#"{"schema_version":1,"id":"terrain.preview.valley","seed":46,"side_samples":33,"spacing_cm":100}"#).unwrap();
    let mut g = Meadow::new(&t);
    g.capture("creator_rules");
    let before = g.city.encode().unwrap();
    g.act(Studio(Test));
    assert!(g.studio.draft.is_some());
    g.act(Studio(Advance(1)));
    assert!(g.city.world.creator.award.is_some());
    g.act(Studio(Test));
    assert_eq!(before, g.city.encode().unwrap());
    g.act(Studio(Book(90)));
    g.act(Studio(Cancel));
    assert!(g.studio.export.is_none());
}
