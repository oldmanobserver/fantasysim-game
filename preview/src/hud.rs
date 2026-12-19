// A compact 3x5 bitmap readout. Negative material tags are reserved for screen geometry.
pub fn panel(width: u32, height: u32, fps: f32) -> Vec<[f32; 6]> {
    let mut data = Vec::new();
    let mut rect = |x: f32, y: f32, w: f32, h: f32, depth: f32, tone: f32| {
        for (i, j) in [(0., 0.), (1., 0.), (0., 1.), (1., 0.), (0., 1.), (1., 1.)] {
            data.push([
                (x + i * w) * 2. / width as f32 - 1.,
                1. - (y + j * h) * 2. / height as f32,
                depth,
                -3.,
                tone,
                0.,
            ]);
        }
    };
    let text = format!("{:.0} FPS  {:.1} MS", fps, 1000. / fps.max(1.));
    rect(12., 12., text.len() as f32 * 12. + 15., 31., 0.002, 0.);
    rect(12., 12., 3., 31., 0.001, 1.);
    for (k, c) in text.chars().enumerate() {
        let rows = match c {
            '0' => [7, 5, 5, 5, 7],
            '1' => [2, 6, 2, 2, 7],
            '2' => [7, 1, 7, 4, 7],
            '3' => [7, 1, 7, 1, 7],
            '4' => [5, 5, 7, 1, 1],
            '5' | 'S' => [7, 4, 7, 1, 7],
            '6' => [7, 4, 7, 5, 7],
            '7' => [7, 1, 2, 2, 2],
            '8' => [7, 5, 7, 5, 7],
            '9' => [7, 5, 7, 1, 7],
            '.' => [0, 0, 0, 0, 2],
            'F' => [7, 4, 6, 4, 4],
            'P' => [7, 5, 7, 4, 4],
            'M' => [5, 7, 7, 5, 5],
            _ => [0; 5],
        };
        for (y, row) in rows.iter().enumerate() {
            for x in 0..3 {
                if row & (4 >> x) != 0 {
                    rect(
                        22. + k as f32 * 12. + x as f32 * 3.,
                        20. + y as f32 * 3.,
                        3.,
                        3.,
                        0.001,
                        1.,
                    );
                }
            }
        }
    }
    data
}
