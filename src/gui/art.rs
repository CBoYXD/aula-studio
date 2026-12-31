//! Deterministic gallery covers. Each texture is built once, on first use.
use super::*;
use std::f32::consts::TAU;
fn rand(n: f32) -> f32 {
    (n.sin() * 4159.213).rem_euclid(1.)
}
fn glow(d: f32, w: f32) -> f32 {
    (-d.abs() / w).exp()
}
fn trail(a: f32) -> f32 {
    (1. - a.rem_euclid(1.)).powi(4)
}
pub(super) fn cover(ctx: &eg::Context, i: usize) -> TextureHandle {
    let (w, h) = (256, 120);
    let mut img = ColorImage::new([w, h], C::BLACK);
    for row in 0..h {
        for col in 0..w {
            let x = col as f32 / w as f32;
            let y = row as f32 / h as f32;
            let dx = (x - 0.5) * 2.1;
            let dy = y - 0.5;
            let r = dx.hypot(dy);
            let a = dy.atan2(dx) / TAU;
            let b = (x * 19.).floor();
            let n = rand(b + 17.);
            let z = rand((x * 58.).floor() + 73. * (y * 27.).floor());
            let (hue, light) = match i {
                0 => {
                    let d = y - 0.49 - 0.24 * (6. * x).sin();
                    (
                        0.52 + x * 0.31 + 0.12 * d,
                        glow(d, 0.13)
                            + 0.9 * glow(d - 0.09 * (x * 13.).cos() - 0.14, 0.036)
                            + 0.52 * glow(d + 0.16, 0.044),
                    )
                }
                1 => (
                    a + 0.64 + r * 0.22,
                    glow(r - 0.32, 0.16)
                        + 0.62 * glow(r - 0.34, 0.025)
                        + 0.32 * glow(r - 0.21, 0.02),
                ),
                2 => (0.96 + 0.23 * dx + 0.1 * dy, 1.15 - 0.8 * r),
                3 => (
                    0.57 + x * 0.06,
                    glow(x - 0.62, 0.042)
                        + 0.6 * glow(x - 0.62, 0.29) * (0.4 + 0.6 * (x * 66.).sin().abs()),
                ),
                4 => {
                    let d =
                        1. - y + 0.19 * (x * 22. + y * 5.).sin() + 0.15 * (x * 41. - y * 4.).cos();
                    (
                        0.14 - 0.17 * d,
                        (1.4 - 1.5 * d).max(0.) + 0.6 * glow(d - 0.5, 0.06),
                    )
                }
                5 => (
                    0.56 + 0.23 * z,
                    z.powi(30) * 1.3 + glow(dx + dy, 0.36) * 0.48,
                ),
                6 => (
                    0.36 + 0.09 * n,
                    if (x * 19.).fract() > 0.79 {
                        0.01
                    } else {
                        trail(y + n) * (0.7 + z)
                    },
                ),
                7 => {
                    let v = (7. * x + 4. * y).sin() + (9. * r + dy).cos();
                    (0.78 + v * 0.17, 0.42 + 0.7 * glow(v, 0.6))
                }
                8 => (
                    0.42,
                    0.86 * trail(a + 0.34) + 0.65 * glow((r * 5.).fract() - 0.5, 0.043),
                ),
                9 => (
                    0.715,
                    glow(
                        dx + 0.21 * (y * 10.).sin() + 0.055 * (y * 52.).cos() + 0.022 * z,
                        0.039,
                    ) * 1.8
                        + glow(dx, 0.44) * 0.43,
                ),
                10 => (
                    0.32 + 0.2 * n,
                    if rand(19. * (y * 9.).floor() + b) > 0.59
                        && (x * 19.).fract() < 0.85
                        && (y * 9.).fract() < 0.85
                    {
                        0.7 + 0.3 * n
                    } else {
                        0.08
                    },
                ),
                11 => (
                    0.075 + n * 0.08,
                    glow((x * 6. + y * 1.3).fract() - 0.5, 0.06)
                        * trail(y + 0.24 * ((x * 6. + y * 1.3).floor()))
                        * 2.
                        + 0.17,
                ),
                12 => (x + 0.5 * y, glow(dy, 0.6)),
                13 => (0.59 + r * 0.18, glow((r * 4.).fract() - 0.35, 0.12)),
                14 => (0.99 + 0.12 * z, (1.1 - r) * z),
                15 => (
                    0.49,
                    if ((x * 12.).fract() < 0.79) && ((y * 6.).fract() < 0.79) {
                        trail(x * 0.8 + (y * 6.).floor() * 0.43)
                    } else {
                        0.03
                    },
                ),
                16 => (
                    0.65 + 0.28 * x,
                    if (x * 19.).fract() < 0.66 && dy.abs() < n * 0.39 + 0.05 {
                        1.
                    } else {
                        0.07
                    },
                ),
                17 => (
                    0.95,
                    glow(dy - (x * 36.).sin() * glow(x - 0.5, 0.16) * 0.48, 0.045)
                        + 0.2 * glow(dy, 0.33),
                ),
                18 => (
                    0.36 - 0.38 * x,
                    if dy.abs() < 0.2 && (x * 19.).fract() < 0.79 {
                        1.
                    } else {
                        0.07
                    },
                ),
                19 => (0.09, glow(r - 0.19 - 0.08 * (a * 58.).cos(), 0.11)),
                20 => (
                    x * 0.85,
                    if (x * 19.).fract() < 0.76 && 1. - y < n * 0.7 + 0.14 {
                        0.98
                    } else {
                        0.09
                    },
                ),
                21 => (
                    0.98 + r * 0.23,
                    glow(r - 0.28, 0.085) + 0.48 * glow(r, 0.32),
                ),
                22 => (
                    0.82 - x * 0.35,
                    glow(dy * (2. - x), 0.22) * ((x * 75.).sin().abs() + 0.2) * x * 2.,
                ),
                23 => (0.71 - 0.52 * (z * (1. - y)), (0.1 + z) * (1.1 - y * 0.8)),
                24 => (
                    0.49 + x * 0.17,
                    glow(y - 0.1 - n * 0.7, 0.06)
                        * (0.25 + 0.95 * ((x * 19.).fract() < 0.8) as u8 as f32),
                ),
                25 => (
                    0.47 + x * 0.4,
                    glow(dy - 0.25 * (x * 16.).cos(), 0.09)
                        + 0.5 * glow(dy - 0.18 * (x * 18.).cos(), 0.04),
                ),
                26 => (0.53, (0.2 + n) * trail(y * 0.8 + n * 1.6) * z * 2.4),
                _ => (
                    if dx < 0. { 0.96 } else { 0.53 },
                    if (x * 24.).fract() < 0.73 && dy.abs() < 0.3 * (1. - dx.abs()) + z * 0.18 {
                        1.
                    } else {
                        0.04
                    },
                ),
            };
            let value = light.clamp(0., 1.);
            let v = [0., 4., 2.].map(|phase| {
                let c = ((hue * 6. + phase).rem_euclid(6.) - 3.).abs();
                (13. + (17. + 205. * (c - 1.).clamp(0., 1.)) * value
                    + 28. * (light - 0.94).clamp(0., 1.)) as u8
            });
            img[(col, row)] = C::from_rgb(v[0], v[1], v[2]);
        }
    }
    ctx.load_texture(format!("cover-{i}"), img, TextureOptions::LINEAR)
}
