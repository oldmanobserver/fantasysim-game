use crate::scene::{Camera, Mesh};
use glam::Vec3;
use observer_content::cottage::{House, Row};
type P = [f32; 3];
const WALL: P = [0.93, 0.746, 0.44];
const DARK: P = [0.136, 0.056, 0.028];
const TRIM: P = [0.29, 0.119, 0.052];
const STONE: P = [5., 0., 0.];
const WOOD: P = [6., 0., 0.];
const TILE: P = [7., 0., 0.];
const GLASS: P = [0.035, 0.12, 0.145];
pub fn center(slot: usize) -> f32 {
    (slot as f32 - 5.) * 12.
}
pub fn camera(slot: usize, mode: u32) -> Camera {
    let x = center(slot);
    let (yaw, pitch, radius, target) = match mode {
        1 => (0., 1.16, 112., [6., 0., -4.]),
        2 => (0.055, -0.073, 11.5, [x, 2.52, 0.]),
        3 => (-0.52, 0.025, 12., [x, 2.7, 0.]),
        4 => (0., 0.56, 33., [x, 1.8, -3.]),
        5 => (0., 0.32, 28., [0., 2., -2.]),
        _ => (0.36, 0.29, 16., [x, 2.5, -2.]),
    };
    Camera {
        yaw,
        pitch,
        radius,
        target: Vec3::from(target),
    }
}
struct Builder {
    mesh: Mesh,
    x: f32,
}
impl Builder {
    fn face(&mut self, p: [P; 4], color: P) {
        let dist = |i: usize, j: usize| Vec3::from(p[i]).distance(Vec3::from(p[j]));
        let u = dist(0, 1) * 0.48;
        let v = dist(0, 2) * 0.53;
        for k in [0, 1, 2, 2, 1, 3] {
            let [x, y, z] = p[k];
            let [r, g, b] = if color[0] >= 5. {
                [
                    color[0],
                    if k % 2 == 0 { 0. } else { u },
                    if k >= 2 { 0. } else { v },
                ]
            } else {
                color
            };
            self.mesh.0.push([x + self.x, y, z, r, g, b]);
        }
    }
    fn block(&mut self, [x, y, z]: P, [w, h, d]: P, col: P) {
        let (a, b, c, e, t) = (x - w / 2., x + w / 2., z - d / 2., z + d / 2., y + h);
        let mut side = |l, r, s, f| self.face([[l, y, s], [r, y, f], [l, t, s], [r, t, f]], col);
        side(a, b, e, e);
        side(b, a, c, c);
        side(a, a, c, e);
        side(b, b, e, c);
        self.face([[a, t, c], [b, t, c], [a, t, e], [b, t, e]], col);
    }
    fn window(&mut self, x: f32, y: f32, z: f32, shutter: P, flowers: bool) {
        self.block([x, y, z], [1.06, 1.22, 0.14], DARK);
        self.block([x, y + 0.09, z + 0.08], [0.87, 1.02, 0.05], GLASS);
        self.block([x, y + 0.08, z + 0.119], [0.059, 1.06, 0.04], WALL);
        self.block([x, y + 0.62, z + 0.119], [0.88, 0.055, 0.04], WALL);
        self.block([x, y - 0.08, z + 0.07], [1.23, 0.13, 0.28], TRIM);
        for s in [-1., 1.] {
            let a = x + s * 0.65;
            self.block([a, y, z], [0.238, 1.17, 0.12], shutter);
            for h in [0.16, 0.89] {
                self.block([a, y + h, z + 0.064], [0.24, 0.065, 0.04], DARK)
            }
        }
        if flowers {
            self.block([x, y - 0.27, z + 0.24], [1.13, 0.26, 0.3], WOOD);
            for i in 0..10 {
                let a = x - 0.48 + i as f32 * 0.105;
                self.block(
                    [a, y - 0.04, z + 0.25],
                    [0.14, 0.14, 0.26],
                    [0.085, 0.27, 0.045],
                );
                self.block(
                    [a, y + 0.065 + (i % 3) as f32 * 0.044, z + 0.29],
                    [0.102, 0.113, 0.12],
                    if i % 2 == 0 {
                        [1., 0.48, 0.035]
                    } else {
                        [0.87, 0.047, 0.072]
                    },
                )
            }
        }
    }
    fn house(&mut self, h: House, outline: bool) {
        let w = h.footprint_cm[0] as f32 / 200.;
        let d = h.footprint_cm[1] as f32 / 100.;
        let door = h.door_cm as f32 / 100.;
        let rise = h.rise();
        let hip = h.hipped();
        let shutter = match (h.facade_seed ^ h.entry_variant) % 4 {
            0 => [0.13, 0.28, 0.16],
            1 => [0.065, 0.28, 0.31],
            2 => [0.57, 0.15, 0.08],
            _ => [0.27, 0.315, 0.1],
        };
        let tiles = match (h.facade_seed / 7) % 3 {
            0 => [10., 0., 0.],
            1 => [13., 0., 0.],
            _ => TILE,
        };

        let wall = match h.facade_seed.wrapping_add(h.entry_variant % 3) % 3 {
            0 => WALL,
            1 => [0.82, 0.57, 0.31],
            _ => [0.85, 0.79, 0.57],
        };
        self.block([0., 0.51, -d / 2.], [2. * w + 0.1, 0.66, d + 0.1], STONE);
        self.block([0., 1.17, -d / 2.], [2. * w, 2.58, d], wall);
        for y in [1.14, 3.43] {
            self.block([0., y, -d / 2.], [2. * w + 0.16, 0.16, d + 0.16], DARK)
        }
        for i in -2..=2 {
            self.block(
                [w * i as f32 / 2., 1.16, -d / 2.],
                [0.135, 2.5, d + 0.18],
                TRIM,
            )
        }
        for s in [-1., 1.] {
            for i in 1..4 {
                let z = -d * i as f32 / 4.;
                self.block([w * s, 1.17, z], [0.16, 2.38, 0.14], TRIM);
                self.block([w * s, 1.48, z + 0.88], [0.12, 1.2, 1.03], DARK);
                self.block([(w + 0.053) * s, 1.58, z + 0.88], [0.06, 0.99, 0.83], GLASS);
                self.block([(w + 0.09) * s, 1.56, z + 0.88], [0.05, 1.04, 0.065], WALL);
            }
        }
        for bay in [-3., -1., 1., 3.] {
            let x = bay * w / 4.;
            if (x - door).abs() > 0.4 {
                self.window(x, 1.61, 0.065, shutter, bay.abs() > 2.)
            }
        }
        self.block([door, 0.83, 0.065], [1.37, 2.32, 0.18], DARK);
        self.block([door, 0.84, 0.17], [1.10, 2.13, 0.095], WOOD);
        self.block(
            [door + 0.34, 1.81, 0.24],
            [0.105, 0.106, 0.09],
            [0.99, 0.51, 0.055],
        );
        for y in [1.12, 2.61] {
            self.block([door - 0.31, y, 0.24], [0.41, 0.062, 0.05], DARK)
        }
        let lamp = door + 0.57;
        self.block([lamp, 2.25, 0.248], [0.15, 0.24, 0.16], [1., 0.52, 0.088]);
        for y in [2.22, 2.49] {
            self.block([lamp, y, 0.248], [0.205, 0.045, 0.2], DARK)
        }
        let porch = if h.porch { 1.2 } else { 0.68 };
        self.block([door, 0.55, porch * 0.5], [1.89, 0.30, porch], STONE);
        self.block([door, 0.55, porch + 0.145], [1.94, 0.15, 0.29], STONE);
        for s in [-1., 1.] {
            self.block(
                [door + s * 0.82, 0.84, porch - 0.13],
                [0.15, 2.29, 0.15],
                WOOD,
            )
        }
        if h.porch {
            for s in [-1., 1.] {
                self.block([door + s * 0.83, 0.82, 0.62], [0.082, 0.5, 0.83], WOOD);
                self.block([door + s * 0.83, 1.31, 0.62], [0.13, 0.08, 0.91], DARK)
            }
        }
        self.face(
            [
                [door - 1., 3.12, porch],
                [door + 1., 3.12, porch],
                [door - 1., 3.58, -0.04],
                [door + 1., 3.58, -0.04],
            ],
            tiles,
        );
        self.block([door, 3.01, porch], [2.06, 0.115, 0.13], DARK);
        self.block([door, 0.552, 2.1], [1.58, 0.021, 4.2], [0.69, 0.45, 0.222]);
        // The roof ridge runs parallel to the street. Hip ends retreat from the gable walls.
        let e = w + 0.39;
        let cap = if hip { w * 0.46 } else { e };
        let top = 3.72 + rise;
        for z in [0.39, -d - 0.39] {
            self.face(
                [
                    [-e, 3.72, z],
                    [e, 3.72, z],
                    [-cap, top, -d / 2.],
                    [cap, top, -d / 2.],
                ],
                tiles,
            );
            self.block([0., 3.56, z], [2. * e + 0.04, 0.17, 0.17], DARK);
        }
        for s in [-1., 1.] {
            let x = if hip { e * s } else { w * s };
            let peak = [cap * s, top, -d / 2.];
            if hip {
                self.face([[x, 3.72, 0.39], [x, 3.72, -d - 0.39], peak, peak], tiles)
            } else {
                let apex = [x, top, -d / 2.];
                self.face([[x, 3.72, 0.], [x, 3.72, -d], apex, apex], wall);
                self.block([x, 3.68, -d / 2.], [0.16, rise, 0.15], DARK);
            }
        }
        self.block(
            [0., top - 0.06, -d / 2.],
            [cap * 2. + 0.16, 0.17, 0.21],
            TRIM,
        );
        // Short garden-facing dormer on the front pitch, away from chimney.
        let dormers: &[f32] = if h.roof_roll % 8 >= 6 && w >= 3.6 {
            &[-1.4, 1.4]
        } else if h.roof_roll % 8 == 3 {
            &[]
        } else if hip {
            &[0.]
        } else {
            &[-0.85]
        };
        for &a in dormers {
            let y = 3.72 + rise * 0.24;
            self.block([a, y - 0.22, -2.02], [1.5, 1.51, 2.58], wall);
            self.block([a, y + 0.07, -0.716], [0.84, 1.04, 0.12], DARK);
            self.block([a, y + 0.17, -0.64], [0.67, 0.84, 0.05], GLASS);
            self.block([a, y + 0.16, -0.605], [0.07, 0.87, 0.04], WALL);
            let peak = [a, y + 1.93, -0.73];
            self.face(
                [
                    [a - 0.75, y + 1.29, -0.73],
                    [a + 0.75, y + 1.29, -0.73],
                    peak,
                    peak,
                ],
                wall,
            );
            for s in [-1., 1.] {
                self.face(
                    [
                        [a + s * 0.91, y + 1.21, -0.54],
                        [a + s * 0.91, y + 1.21, -d / 2.],
                        [a, y + 1.94, -0.54],
                        [a, y + 1.94, -d / 2.],
                    ],
                    tiles,
                )
            }
            self.block([a, y + 0.01, -0.62], [1.04, 0.095, 0.23], TRIM);
        }
        let x = w - 0.74;
        self.block([x, 3.72, -d / 2.], [0.74, 3.86, 0.74], STONE);
        self.block([x, 7.46, -d / 2.], [0.9, 0.19, 0.91], DARK);
        self.block([x, 7.65, -d / 2.], [0.72, 0.21, 0.72], STONE);
        if outline {
            let mark = [0.08, 0.96, 0.87];
            for x in [-w - 0.1, w + 0.1] {
                self.block([x, 0.58, -d / 2.], [0.09, 0.11, d], mark)
            }
            for z in [0.10, -d - 0.10] {
                self.block([0., 0.58, z], [2. * w, 0.11, 0.09], mark)
            }
            self.block([door, 0.58, 2.8], [0.14, 0.08, 2.4], mark);
        }
    }
}
fn tree(m: &mut Mesh, x: f32, z: f32, h: f32) {
    m.ring([x, 0.53, z], 0.31, 0.16, h * 0.64, 7, TRIM);
    for (a, b, c, r) in [
        (0., 0., 0., 1.),
        (1.1, -0.43, 0.15, 0.74),
        (-1.04, -0.65, -0.16, 0.78),
        (0.24, -0.6, 0.9, 0.72),
    ] {
        let color = [
            0.12 + r * 0.075,
            0.21 + r * 0.16 + 0.047 * (x + z).sin(),
            0.041,
        ];
        let y = h * 0.59 + b;
        m.ring([x + a, y, z + c], 0.34 * r, 1.93 * r, 1.5 * r, 8, color);
        m.ring(
            [x + a, y + 1.5 * r, z + c],
            1.93 * r,
            0.95 * r,
            1.64 * r,
            8,
            color,
        );
    }
}
pub fn build(row: &Row, mark: Option<usize>) -> Mesh {
    let mut b = Builder {
        mesh: Mesh::default(),
        x: 0.,
    };
    b.block([0., 0.1, 0.], [350., 0.44, 300.], [0.24, 0.44, 0.104]);
    b.block([6., 0.54, 5.55], [180., 0.016, 3.1], [0.67, 0.44, 0.25]);
    for i in 0..48 {
        let x = i as f32 * 4. - 88.;
        tree(
            &mut b.mesh,
            x,
            -21. + 2. * x.sin(),
            8. + 3. * (x * 1.3).cos(),
        );
        b.mesh.ring(
            [x, -2., -45.],
            15.,
            2.,
            12. + (x * 0.22).sin() * 6.,
            9,
            [0.15, 0.33, 0.19],
        );
    }
    for i in 0..115 {
        let x = i as f32 * 1.46 - 78.;
        let z = 7.45 + 0.12 * (x * 0.87).sin();
        b.mesh
            .ring([x, 0.48, z], 0.28, 0.11, 0.16, 6, [0.42, 0.36, 0.26]);
    }
    for (i, h) in row.plots.iter().enumerate() {
        b.x = center(i);
        b.house(*h, mark == Some(i));
        tree(&mut b.mesh, b.x + 4.5, -12., 7.4);
        for j in 0..4 {
            let z = -11. - j as f32 * 0.78;
            b.block([-1.3, 0.55, z], [5.6, 0.11, 0.63], [0.235, 0.104, 0.04]);
            for k in 0..12 {
                b.block(
                    [k as f32 * 0.46 - 3.8, 0.64, z],
                    [0.32, 0.21, 0.41],
                    [0.23, 0.54, 0.056],
                )
            }
        }
        for j in 0..10 {
            b.block([5.95, 0.54, 3.5 - 1.9 * j as f32], [0.12, 1., 0.12], TRIM);
        }
        for y in [0.85, 1.24] {
            b.block([5.95, y, -5.], [0.1, 0.11, 17.], WOOD)
        }
        for j in 0..54 {
            let x = ((j * 23) % 53) as f32 * 0.21 - 5.5;
            let z = 1.4 + ((j * 13 + i * 5) % 31) as f32 * 0.076;
            if (x - h.door_cm as f32 / 100.).abs() > 1.05 && x > -4.5 {
                b.mesh.ring(
                    [b.x + x, 0.54, z],
                    0.075,
                    0.,
                    0.14 + 0.05 * x.sin(),
                    4,
                    [0.21, 0.39, 0.043],
                );
            }
        }
        for j in 0..12 {
            let x = j as f32 * 0.92 - 5.;
            if (x - h.door_cm as f32 / 100.).abs() < 1.6 || x < -4.4 {
                continue;
            }
            b.mesh.ring(
                [b.x + x, 0.54, 2.9],
                0.48,
                0.29,
                0.52 + (x * 4.).sin() * 0.12,
                6,
                [0.095, 0.31, 0.069],
            );
            for k in 0..3 {
                b.block(
                    [x + k as f32 * 0.147 - 0.15, 0.97, 3.04],
                    [0.103, 0.14, 0.12],
                    if j % 2 == 0 {
                        [0.91, 0.19, 0.064]
                    } else {
                        [0.95, 0.71, 0.16]
                    },
                )
            }
        }
    }
    b.mesh
}

pub struct Studio {
    pub row: Row,
    pub slot: usize,
    pub mode: u32,
    pub active: bool,
    outline: bool,
    notice: String,
}
impl Studio {
    pub fn new(row: Row) -> Self {
        Self {
            row,
            slot: 5,
            mode: 0,
            active: true,
            outline: false,
            notice: "F5 save   F9 load   V valley".into(),
        }
    }
    pub fn pose(&self) -> Camera {
        if self.active {
            camera(self.slot, self.mode)
        } else {
            Camera::default()
        }
    }
    pub fn refresh(&self, gpu: &mut crate::gpu::Gpu) {
        if self.active && self.mode == 5 {
            gpu.set_row(Some(&comparison(&self.row, self.slot)), None);
            return;
        }
        gpu.set_row(
            self.active.then_some(&self.row),
            self.outline.then_some(self.slot),
        );
    }
    pub fn title(&self) -> String {
        if self.mode == 5 {
            return "G05 | Roof comparison | Current, next, alternate | H cycle   5 return".into();
        }
        let h = self.row.plots[self.slot];
        format!(
            "G05 | Plot {}/12 | {} x {} m | {} | L door {} | H roof   C compare   Tab next   5-9 views   {}",
            self.slot + 1,
            h.footprint_cm[0] as f32 / 100.,
            h.footprint_cm[1] as f32 / 100.,
            if h.hipped() { "Hip" } else { "Gable" },
            if h.locked { "locked" } else { "free" },
            self.notice
        )
    }
    pub fn input(
        &mut self,
        key: winit::keyboard::KeyCode,
        cam: &mut Camera,
        gpu: &mut crate::gpu::Gpu,
    ) -> bool {
        use winit::keyboard::KeyCode::*;
        let dir = std::env::var_os("LOCALAPPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "target".into())
            .join("FantasyObserver")
            .join("G05");
        let mut pose = false;
        match key {
            KeyV => {
                self.active = !self.active;
                pose = true;
            }
            Digit5 | Digit6 | Digit7 | Digit8 | Digit9 => {
                self.active = true;
                self.mode = match key {
                    Digit5 => 0,
                    Digit6 => 1,
                    Digit7 => 2,
                    Digit8 => 3,
                    _ => 4,
                };
                pose = true;
            }
            Digit1 | Digit2 | Digit3 | Digit4 => {
                if self.active {
                    self.active = false;
                    self.refresh(gpu)
                }
                return false;
            }
            _ if !self.active => return false,
            Tab | ArrowRight | ArrowLeft => {
                self.slot = (self.slot + if key == ArrowLeft { 11 } else { 1 }) % 12;
                self.mode = 0;
                pose = true;
            }
            KeyC => {
                self.mode = if self.mode == 5 { 0 } else { 5 };
                pose = true;
            }
            KeyL => {
                let h = &mut self.row.plots[self.slot];
                h.locked = !h.locked;
            }
            KeyH => self.row.plots[self.slot].reroll(),
            KeyB => self.row.plots[self.slot].vary(),
            KeyX => self.outline = !self.outline,
            KeyN => {
                let mut kit = self.row.kit.clone();
                kit.seed = kit.seed.wrapping_add(1);
                self.row = Row::new(&kit, &self.row.materials);
                self.notice = format!("New row seed {}", kit.seed);
            }
            F5 => {
                self.notice = match self.row.save(&dir, self.slot) {
                    Ok(n) => format!("Saved revision {n}"),
                    Err(e) => format!("Save failed {e}"),
                }
            }
            F9 => match self.row.reload(&dir) {
                Ok(p) => {
                    self.row = p.row;
                    self.slot = p.slot;
                    self.mode = 0;
                    pose = true;
                    self.notice = format!("Loaded revision {}", p.revision)
                }
                Err(e) => self.notice = format!("Load failed {e}"),
            },
            _ => return false,
        }
        self.refresh(gpu);
        if pose {
            *cam = self.pose()
        }
        true
    }
}

// Comparison is a disposable layout. Never replace the underlying neighbors.
pub fn comparison(row: &Row, slot: usize) -> Row {
    let mut copy = row.clone();
    let h = row.plots[slot];
    for (i, n) in [0, 1, 4].into_iter().enumerate() {
        copy.plots[i + 4] = House {
            roof_roll: h.roof_roll.wrapping_add(n),
            ..h
        };
    }
    copy
}
#[test]
fn compare_without_mutation() {
    let r = Row::new(&Default::default(), &Default::default());
    let c = comparison(&r, 5);
    assert_eq!(c.plots[4], r.plots[5]);
    assert_ne!(c.plots[4].hipped(), c.plots[5].hipped());
    assert_eq!(c.plots[4].anchors(), c.plots[6].anchors());
    assert_ne!(c.plots[4].rise(), c.plots[6].rise());
    assert!(build(&r, None).0.iter().flatten().all(|f| f.is_finite()));
}
