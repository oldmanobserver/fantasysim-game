//! Miniatures for the Free Build belt. Coordinates use a 36 by 32 drawing area.
use super::super::ui::Canvas;
use super::Button;
type Ink = [f32; 3];
type Point = [f32; 2];
const DARK: Ink = [0.041, 0.019, 0.009];
const UMBER: Ink = [0.193, 0.067, 0.016];
const OCHRE: Ink = [0.512, 0.225, 0.038];
const GOLD: Ink = [0.954, 0.566, 0.091];
const LIGHT: Ink = [1., 0.92, 0.56];
const BONE: Ink = [0.92, 0.743, 0.475];
const TEAL: Ink = [0.034, 0.205, 0.334];
const RED: Ink = [0.665, 0.064, 0.022];

struct Miniature<'a> {
    c: &'a mut Canvas<Button>,
    x: f32,
    y: f32,
}
impl Miniature<'_> {
    fn tri(&mut self, ink: Ink, a: Point, b: Point, d: Point) {
        self.c
            .triangle([a, b, d].map(|[u, v]| [u + self.x, v + self.y]), ink);
    }
    fn quad(&mut self, ink: Ink, a: Point, b: Point, d: Point, e: Point) {
        self.tri(ink, a, b, d);
        self.tri(ink, a, d, e);
    }
    fn bar(&mut self, ink: Ink, x: f32, y: f32, w: f32, h: f32) {
        self.c.rect([x + self.x, y + self.y, w, h], ink)
    }
    fn oval(&mut self, ink: Ink, x: f32, y: f32, w: f32, h: f32) {
        let mut a = [x + w, y];
        for n in 1..=12 {
            let (s, c) = (std::f32::consts::TAU * n as f32 / 12.).sin_cos();
            let b = [x + w * c, y + h * s];
            self.tri(ink, [x, y], a, b);
            a = b;
        }
    }
    fn road(&mut self) {
        let at = |u: f32, t: f32| {
            [
                16. - 15. * t + (15. + 10. * t) * u,
                3. + 24. * t + u * (1. + 2. * t),
            ]
        };
        self.quad(UMBER, at(0., 0.), at(1., 0.), [26., 32.], [1., 29.]);
        self.quad(BONE, at(0., 0.), at(1., 0.), at(1., 1.), at(0., 1.));
        self.quad(DARK, at(0.1, 0.), at(0.91, 0.), at(0.91, 1.), at(0.1, 1.));
        for row in 0..6 {
            let t = (row as f32 / 6.).powf(1.43);
            let v = ((row + 1) as f32 / 6.).powf(1.43);
            let count = 3 + row % 2;
            for col in 0..count {
                let a = 0.1 + 0.81 * col as f32 / count as f32;
                let b = a + 0.81 / count as f32 - 0.035;
                let stone = [
                    [0.46, 0.345, 0.278],
                    [0.343, 0.274, 0.242],
                    [0.51, 0.458, 0.401],
                ][(col + row) % 3];
                self.quad(
                    stone,
                    at(a, t),
                    at(b, t),
                    at(b, v - 0.028),
                    at(a, v - 0.028),
                );
                self.tri(BONE, at(a, t), at(b, t), at(a, t + 0.04));
            }
        }
    }
    fn zones(&mut self) {
        let at = |u: f32, v: f32| [14. + 21. * u - 13. * v, 4. + 4. * u + 19. * v];
        self.quad(UMBER, at(0., 0.), at(1., 0.), [22., 30.], [1., 26.]);
        self.quad(GOLD, at(0., 0.), at(1., 0.), at(1., 1.), at(0., 1.));
        for (a, b, k) in [
            (0.05, 0.06, [0.38, 0.62, 0.042]),
            (0.54, 0.06, [0.26, 0.398, 0.027]),
            (0.05, 0.54, [0.165, 0.32, 0.034]),
            (0.54, 0.54, [0.388, 0.49, 0.057]),
        ] {
            self.quad(
                k,
                at(a, b),
                at(a + 0.4, b),
                at(a + 0.4, b + 0.4),
                at(a, b + 0.4),
            );
            self.tri(
                [0.55, 0.723, 0.09],
                at(a, b),
                at(a + 0.4, b),
                at(a, b + 0.1),
            );
        }
    }
    fn cottage(&mut self) {
        self.quad(UMBER, [16., 13.], [32., 14.], [32., 26.], [17., 30.]);
        self.quad(
            [0.59, 0.32, 0.118],
            [18., 17.],
            [31., 17.],
            [31., 25.],
            [18., 28.],
        );
        self.quad(BONE, [5., 15.], [18., 16.], [18., 29.], [5., 26.]);
        self.tri(LIGHT, [4., 16.], [12., 7.], [20., 17.]);
        for x in [5., 16., 24., 30.] {
            self.bar(UMBER, x, 16., 1.5, 11.);
        }
        self.bar(DARK, 10., 20., 4., 8.);
        self.bar(UMBER, 11., 21., 2., 7.);
        self.bar(GOLD, 12., 23., 1., 1.);
        for x in [19., 26.] {
            self.bar(DARK, x, 19., 3., 5.);
            self.bar(GOLD, x, 20., 2., 2.);
        }
        self.bar(UMBER, 11., 9., 1., 8.);
        self.bar(UMBER, 5., 16., 13., 1.4);
        self.quad(DARK, [11., 4.], [26., 5.], [35., 17.], [22., 20.]);
        self.quad(RED, [11., 3.], [26., 5.], [35., 16.], [22., 18.]);
        for n in 0..3 {
            let x = n as f32 * 2.9;
            let y = n as f32 * 3.7;
            self.tri(
                [0.956, 0.232, 0.043],
                [12. + x, 4. + y],
                [25. + x, 5. + y],
                [14. + x, 6. + y],
            );
        }
        self.quad(RED, [1., 16.], [11., 3.], [12., 7.], [4., 18.]);
        self.quad(LIGHT, [1., 16.], [11., 3.], [12., 4.], [2., 17.]);
        self.quad(UMBER, [10., 5.], [11., 3.], [23., 18.], [20., 19.]);
        self.bar(BONE, 23., 2., 4., 7.);
        self.bar(UMBER, 26., 2., 2., 7.);
        self.bar(LIGHT, 22., 1., 6., 2.);
    }
    fn tree(&mut self) {
        self.quad(UMBER, [15., 14.], [20., 14.], [21., 30.], [13., 30.]);
        self.tri(OCHRE, [15., 29.], [16., 18.], [18., 28.]);
        self.tri(UMBER, [7., 15.], [16., 26.], [17., 18.]);
        self.tri(UMBER, [19., 26.], [29., 14.], [18., 21.]);
        for (x, y, w) in [
            (24., 14., 9.),
            (12., 15., 9.),
            (17., 9., 9.),
            (25., 11., 7.),
            (11., 12., 7.),
            (18., 15., 7.),
        ] {
            self.oval([0.03, 0.106, 0.016], x, y + 2., w, w * 0.8);
            self.oval([0.116, 0.29, 0.015], x - 1., y, w * 0.87, w * 0.74);
            self.oval([0.342, 0.503, 0.026], x - 2., y - 2., w * 0.69, w * 0.43);
            self.oval([0.602, 0.717, 0.073], x - 3., y - 3., w * 0.42, w * 0.226);
        }
    }
    fn lens(&mut self) {
        self.quad(UMBER, [19., 20.], [23., 16.], [35., 27.], [29., 32.]);
        self.quad(GOLD, [21., 20.], [23., 18.], [34., 27.], [32., 29.]);
        for (k, x, y, r) in [
            (OCHRE, 14., 13., 12.),
            (LIGHT, 14., 12., 11.5),
            (GOLD, 14., 13., 10.6),
            (DARK, 14., 13., 9.),
            (TEAL, 14., 13., 8.),
            ([0.119, 0.597, 0.758], 13., 11., 6.),
        ] {
            self.oval(k, x, y, r, r);
        }
        self.oval([1.; 3], 10., 9., 2.7, 1.8);
        self.tri([0.57, 0.93, 1.], [8., 14.], [16., 6.], [18., 7.]);
    }
    fn pick(&mut self) {
        self.quad(UMBER, [3., 27.], [25., 4.], [29., 8.], [7., 31.]);
        self.quad(GOLD, [3., 27.], [25., 4.], [26., 5.], [5., 29.]);
        self.tri([0.27, 0.32, 0.38], [8., 2.], [27., 8.], [34., 25.]);
        self.tri([0.68, 0.72, 0.78], [8., 2.], [24., 4.], [29., 11.]);
        self.tri([0.9, 0.93, 1.], [34., 25.], [25., 6.], [31., 11.]);
        self.quad(RED, [16., 13.], [20., 9.], [24., 13.], [20., 17.]);
        self.oval(LIGHT, 21., 13., 1.2, 1.2);
    }
    fn city(&mut self) {
        for (x, y, col) in [(3., 16., TEAL), (24., 15., TEAL), (13., 10., RED)] {
            self.bar(BONE, x, y, 9., 13.);
            self.bar(OCHRE, x + 6., y, 3., 13.);
            self.bar(DARK, x + 2., y + 3., 2., 4.);
            self.tri(col, [x - 2., y + 1.], [x + 4., y - 9.], [x + 11., y + 1.]);
            self.tri(
                [0.439, 0.654, 0.862],
                [x - 2., y + 1.],
                [x + 4., y - 9.],
                [x + 2., y],
            );
            self.oval(GOLD, x + 4., y - 8., 1.4, 1.3);
        }
        self.bar(BONE, 8., 21., 20., 9.);
        for x in [8., 14., 20., 26.] {
            self.bar(BONE, x, 18., 3., 4.);
        }
        self.oval(DARK, 18., 26., 4., 3.8);
        self.bar(DARK, 14., 26., 8., 4.);
        self.bar(UMBER, 16., 26., 4., 4.);
    }
    fn coins(&mut self) {
        for (x, y, n) in [(19., 19., 4), (10., 25., 4), (25., 27., 3)] {
            for j in 0..n {
                let t = y - j as f32 * 3.65;
                self.oval(UMBER, x, t + 1., 8., 3.45);
                self.oval(OCHRE, x, t, 8., 3.28);
                self.bar(LIGHT, x - 6., t - 2., 2., 3.);
                self.oval(GOLD, x, t - 1.6, 8., 2.73);
                self.oval(LIGHT, x - 1., t - 2., 5.3, 1.78);
                self.oval(OCHRE, x, t - 2., 2.66, 1.09);
            }
        }
    }
    fn banner(&mut self) {
        self.bar(UMBER, 6., 3., 3., 28.);
        self.bar(GOLD, 6., 2., 1.4, 28.);
        self.oval(LIGHT, 7., 2., 2., 2.);
        self.quad(OCHRE, [9., 4.], [20., 6.], [20., 22.], [9., 20.]);
        self.quad(RED, [18., 6.], [33., 4.], [30., 12.], [18., 14.]);
        self.tri(RED, [18., 11.], [33., 20.], [18., 22.]);
        self.quad(RED, [9., 5.], [20., 6.], [20., 21.], [9., 18.]);
        self.tri(LIGHT, [9., 4.], [20., 6.], [9., 6.]);
        self.quad(GOLD, [18., 6.], [21., 14.], [18., 20.], [15., 13.]);
        self.quad(LIGHT, [12., 13.], [18., 11.], [24., 13.], [18., 15.]);
    }
    fn scales(&mut self) {
        self.bar(OCHRE, 16., 6., 4., 23.);
        self.bar(LIGHT, 16., 5., 1.5, 21.);
        self.bar(GOLD, 4., 7., 28., 2.);
        self.oval(GOLD, 18., 6., 3.2, 3.2);
        self.oval(LIGHT, 17., 5., 1.6, 1.6);
        self.tri(GOLD, [18., 22.], [7., 29.], [29., 29.]);
        self.bar(OCHRE, 7., 29., 22., 2.);
        for x in [7., 29.] {
            for side in [-1., 1.] {
                self.quad(
                    BONE,
                    [x - 0.5, 8.],
                    [x + 0.5, 8.],
                    [x + side * 6. + 0.5, 19.],
                    [x + side * 6. - 0.5, 19.],
                );
            }
            self.oval(OCHRE, x, 19., 6.5, 3.7);
            self.oval(GOLD, x, 18., 6.5, 2.8);
            self.oval(LIGHT, x, 17., 6.5, 1.);
        }
    }
}
pub(super) fn icon(c: &mut Canvas<Button>, x: f32, y: f32, i: usize) {
    let mut p = Miniature {
        c,
        x: x - 4.5,
        y: y - 3.,
    };
    p.oval([0.006, 0.007, 0.009], 18., 28., 15., 3.7);
    match i {
        0 => p.road(),
        1 => p.zones(),
        2 => p.cottage(),
        3 => p.tree(),
        4 => p.lens(),
        5 => p.pick(),
        6 => p.city(),
        7 => p.coins(),
        8 => p.banner(),
        9 => p.scales(),
        _ => {}
    }
}
