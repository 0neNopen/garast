//! Garast's Liquid Glass geometric "G" monogram. Colors are sampled in sRGB on a
//! 100-unit artboard. Averaging over transparent samples gives Win32 premultiplied BGRA.

fn raster(size: u32, sample: impl Fn(f32, f32) -> Option<[f32; 3]>) -> Vec<u8> {
    let grid = if size <= 48 { 8 } else { 4 };
    let unit = 100.0 / (grid * size) as f32;
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let mut total = [0.; 4];
            for j in 0..grid {
                for i in 0..grid {
                    let at = |p, sub| ((p * grid + sub) as f32 + 0.5) * unit;
                    if let Some([r, g, b]) = sample(at(x, i), at(y, j)) {
                        total[0] += b;
                        total[1] += g;
                        total[2] += r;
                        total[3] += 255.;
                    }
                }
            }
            pixels.extend(total.map(|v| (v / (grid * grid) as f32).round() as u8));
        }
    }
    pixels
}

// Signed distance to a rounded box with its straight sides shortened by r.
fn rounded(dx: f32, dy: f32, r: f32) -> f32 {
    dx.max(dy).min(0.) + (dx.max(0.).powi(2) + dy.max(0.).powi(2)).sqrt() - r
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0., 1.);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Signed distance to a horizontal capsule from x0 to x1 at height cy with radius r.
fn hcapsule(x: f32, y: f32, x0: f32, x1: f32, cy: f32, r: f32) -> f32 {
    let cx = x.clamp(x0, x1);
    (x - cx).hypot(y - cy) - r
}

/// Distance to the sweeping C-arc of the geometric G (open on the upper-right).
/// Uses an architectural chamfer cut along the upper-right opening at -36 deg.
fn g_arc_sdf(x: f32, y: f32, r_in: f32, r_out: f32, cut_deg: f32) -> f32 {
    let dx = x - 50.;
    let dy = y - 50.;
    let r = dx.hypot(dy);
    let mid = (r_in + r_out) * 0.5;
    let half = (r_out - r_in) * 0.5;
    let ring = (r - mid).abs() - half;

    let cut = cut_deg.to_radians();
    // Normal pointing into the upper-right opening (above y=50 and clockwise from -cut_deg).
    let nx = -cut.sin();
    let ny = cut.cos();
    // Distance into the excluded upper-right wedge: y < 50 AND below the upper chamfer line.
    let below_upper = dx * nx + dy * ny;
    let above_mid = -dy;
    if dx > 0. && above_mid > 0. && below_upper > 0. {
        // Inside the open wedge: compute true Euclidean distance to the nearest boundary.
        let dist_upper = {
            let proj = (dx * cut.cos() + dy * cut.sin()).clamp(r_in, r_out);
            (dx - proj * cut.cos()).hypot(dy - proj * cut.sin())
        };
        let dist_lower = {
            let proj = dx.clamp(r_in, r_out);
            (dx - proj).hypot(dy)
        };
        return dist_upper.min(dist_lower);
    }
    ring
}

/// Full-color icon for the executable and both window icon sizes.
pub fn render(size: u32) -> Vec<u8> {
    raster(size, |x, y| {
        let dx = (x - 50.).abs();
        let dy = (y - 50.).abs();
        let edge = rounded(dx - 26., dy - 26., 22.);
        if edge > 0. {
            return None;
        }
        if edge > -0.7 {
            return Some([7., 10., 16.]);
        }

        // Deep obsidian-slate glass backdrop with subtle overhead ambient sheen.
        let diag = ((x + y) * 0.5 - 8.) / 84.;
        let mut glass = mix([16., 21., 33.], [29., 38., 56.], diag);
        let glow = (1. - (x - 32.).hypot(y - 22.) / 56.).clamp(0., 1.);
        glass = mix(glass, [74., 98., 134.], glow * glow * 0.30);
        // Subtle 1px specular glass rim strongest along the top-left curve.
        if edge > -1.75 {
            let rim_falloff = (0.44 - 0.0034 * y - 0.0012 * x).clamp(0.06, 0.44);
            glass = mix(glass, [255.; 3], rim_falloff);
        }

        // Soft cast shadow behind the floating glass G for depth.
        let sh_arc = g_arc_sdf(x, y - 2.6, 17.5, 30.5, -36.);
        let sh_bar =
            hcapsule(x, y - 2.6, 54.5, 74.0, 52.0, 6.2).max((x - 50.).hypot(y - 52.6) - 30.5);
        let sh_dist = sh_arc.min(sh_bar);
        if sh_dist < 4.5 {
            let shadow = ((4.5 - sh_dist) / 4.5).clamp(0., 1.);
            glass = mix(glass, [5., 7., 12.], shadow * shadow * 0.55);
        }

        // Layer B: Floating horizontal frosted glass crossbar of the G.
        let r_from_center = (x - 50.).hypot(y - 50.);
        let bar_raw = hcapsule(x, y, 54.5, 76.0, 52.0, 6.2);
        let bar = bar_raw.max(r_from_center - 30.5);

        // Layer A: Sweeping platinum-silver frosted glass C-arc.
        let arc = g_arc_sdf(x, y, 17.5, 30.5, -36.);

        if bar <= 0. {
            let t = (y - 45.8) / 12.4;
            let mut tone = mix([234., 243., 252.], [136., 172., 212.], t);
            // Crisp specular top highlight & soft frosted rim.
            if bar > -1.25 {
                tone = mix(tone, [255.; 3], (0.88 - 0.55 * t).clamp(0.18, 0.88));
            }
            return Some(tone);
        }

        if arc <= 0. {
            let grad = ((x - 19.) * 0.35 + (y - 19.) * 0.65) / 62.;
            let mut tone = mix([246., 249., 253.], [150., 176., 204.], grad);
            // Subtle refraction facet shadow cast where the crossbar meets the right arc.
            if x > 62. && y > 56. && y < 65. {
                let s = (1. - (y - 58.2).abs() / 6.0).clamp(0., 1.);
                tone = mix(tone, [64., 86., 116.], s * 0.38);
            }
            // Crisp specular edge catching light along the upper-left curve.
            if arc > -1.15 {
                let rim = (0.85 - 0.55 * grad).clamp(0.20, 0.85);
                tone = mix(tone, [255.; 3], rim);
            }
            return Some(tone);
        }

        Some(glass)
    })
}

/// High-contrast optical silhouette for 16px/32px Windows notification area icons.
pub fn tray_glyph(size: u32, light_taskbar: bool) -> Vec<u8> {
    let color = if light_taskbar { [0.; 3] } else { [255.; 3] };
    raster(size, |x, y| {
        let r = (x - 50.).hypot(y - 50.);
        let arc = g_arc_sdf(x, y, 23.0, 44.0, -38.);
        let bar = hcapsule(x, y, 54.0, 88.0, 52.5, 9.2).max(r - 44.0);
        (arc <= 0. || bar <= 0.).then_some(color)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_icon_is_premultiplied_and_draws_a_geometric_g() {
        for n in [16, 32, 256] {
            let pixels = render(n);
            assert_eq!(pixels.len(), (4 * n * n) as usize);
            assert!(pixels
                .chunks_exact(4)
                .all(|p| p[..3].iter().all(|&c| c <= p[3])));
            let at = |x: u32, y: u32| {
                let idx = ((n * y / 100 * n + n * x / 100) * 4) as usize;
                pixels[idx + 2] // red channel in BGRA
            };
            // Transparent outer corner.
            assert_eq!(pixels[3], 0);
            // Bright G ribbon at top (50, 26), left (26, 50), bottom (50, 74), and crossbar (64, 52).
            assert!(at(50, 26) > 180, "top arc");
            assert!(at(26, 50) > 160, "left arc");
            assert!(at(50, 74) > 130, "bottom arc");
            assert!(at(64, 52) > 160, "crossbar");
            // Dark glass interior at center (50, 42) and open upper-right aperture (72, 38).
            assert!(at(50, 42) < 80, "hollow center");
            assert!(at(72, 38) < 80, "upper-right aperture");
        }
    }

    #[test]
    fn brand_icon_tray_cutout_reverses_on_a_light_taskbar() {
        for size in [16, 32] {
            let white = tray_glyph(size, false);
            let black = tray_glyph(size, true);
            for (a, b) in white.chunks_exact(4).zip(black.chunks_exact(4)) {
                assert_eq!(a, [a[3]; 4]);
                assert_eq!(b, [0, 0, 0, a[3]]);
            }
            let alpha =
                |x: u32, y: u32| white[((size * y / 100 * size + size * x / 100) * 4 + 3) as usize];
            // Left arc, top arc, and crossbar are opaque; center hollow is transparent.
            assert!(alpha(16, 50) > 200);
            assert!(alpha(50, 16) > 200);
            assert!(alpha(68, 52) > 200);
            assert_eq!(alpha(42, 50), 0);
        }
    }

    #[test]
    fn brand_icon_assets_contain_all_seven_images_and_the_standalone_mark() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let _live = crate::platform::live_test_lock();
        let _ole = crate::platform::OleGuard::new().unwrap();
        let ico = std::fs::read(dir.join("garast.ico")).unwrap();
        assert_eq!(ico[..6], [0, 0, 1, 0, 7, 0]);
        let mut offset = 6 + 16 * 7;
        for (i, n) in [16u32, 24, 32, 48, 64, 128, 256].into_iter().enumerate() {
            let entry = &ico[6 + i * 16..][..16];
            assert_eq!(entry[..8], [n as u8, n as u8, 0, 0, 1, 0, 32, 0]);
            assert_eq!(
                offset,
                u32::from_le_bytes(entry[12..].try_into().unwrap()) as usize
            );
            let end = offset + u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
            let png = &ico[offset..end];
            assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
            assert_eq!(png[16..20], n.to_be_bytes());
            assert_eq!(png[20..24], n.to_be_bytes());
            assert_eq!(&png[png.len() - 8..][..4], b"IEND");
            let decoded = crate::platform::icons::decode_square(png, |side| side).unwrap();
            assert_eq!(decoded.width, n);
            assert!(
                decoded
                    .bgra
                    .into_iter()
                    .zip(render(n))
                    .all(|(a, b)| a.abs_diff(b) <= 1),
                "stale ICO at {n}px"
            );
            offset = end;
        }
        assert_eq!(offset, ico.len());
        let svg = std::fs::read_to_string(dir.join("garast-logo.svg")).unwrap();
        assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>"));
        for part in [
            "http://www.w3.org/2000/svg",
            "viewBox=\"0 0 100 100\"",
            "<path",
            "<rect",
            "#F6F9FD",
            "#88ACD4",
        ] {
            assert!(svg.contains(part));
        }
    }
}
