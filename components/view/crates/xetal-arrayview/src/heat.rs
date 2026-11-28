//! Colors by magnitude: white to red for values of one sign, blue
//! through white to red when they cross zero (attention scores and
//! weights read either way).

/// The color of `x` among values from `lo` to `hi`, as `#rrggbb`.
pub fn color(x: f64, lo: f64, hi: f64) -> String {
    let (r, g, b) = if lo < 0.0 && hi > 0.0 {
        let t = (x / lo.abs().max(hi)).clamp(-1.0, 1.0);
        if t >= 0.0 {
            mix(t, (214, 39, 40))
        } else {
            mix(-t, (31, 119, 180))
        }
    } else {
        let span = hi - lo;
        let t = if span > 0.0 { (x - lo) / span } else { 0.5 };
        mix(t.clamp(0.0, 1.0), (214, 39, 40))
    };
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// White mixed with `to` by `t` (0 white, 1 `to`).
fn mix(t: f64, to: (u8, u8, u8)) -> (u8, u8, u8) {
    let one = |c: u8| (255.0 + (f64::from(c) - 255.0) * t).round() as u8;
    (one(to.0), one(to.1), one(to.2))
}
