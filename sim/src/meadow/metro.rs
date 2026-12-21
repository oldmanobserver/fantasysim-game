//! Reproducible load for the simulation and offscreen desktop benchmarks.
use super::*;
pub fn metro(rows: i32) -> Result<City, String> {
    if !(1..=19).contains(&rows) {
        return Err("Use 1..19 rows per level".into());
    }
    let mut c = City::new(46, [36, 12, 16, 30, 24]);

    for layer in 0..2 {
        let at = |x, z| layer * PLANE + tile(x, z).unwrap();
        if layer == 1 {
            c.build_layer(at(0, 0), at(95, rows * 5 - 1), Build::Dig)?;
        }
        for row in 0..rows {
            let z = 5 * row + 3;
            for x in [0, 48] {
                for (a, b, y, k) in [
                    (0, 46, 0, Road),
                    (0, 43, 1, Homes),
                    (0, 10, -3, Farms),
                    (11, 18, -1, Commerce),
                    (19, 28, -1, Industry),
                    (29, 36, -1, Commerce),
                    (37, 46, -3, Farms),
                ] {
                    let end = if y < 0 { -1 } else { y };
                    if c.edit(at(x + a, z + y), at(x + b, z + end), k) == 0 {
                        return Err(format!("layer {layer} empty {k:?} at {x},{z}"));
                    }
                }
            }
        }
    }
    Ok(c)
}
