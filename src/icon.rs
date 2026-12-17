// Shared by the Windows shell resources and the native window.
pub const CRIMSON: u32 = 0xe61924ff;

pub fn pixels(size: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            // Supersample in the original 64-unit coordinate system.
            let mut covered = 0;
            let mut triangle = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let sample = |v: u32| (v as f32 + 0.5) * 16. / size as f32;
                    let u = sample(4 * x + sx);
                    let v = sample(4 * y + sy);
                    let dx = u - u.clamp(18., 46.);
                    let dy = v - v.clamp(18., 46.);
                    if dx * dx + dy * dy <= 18. * 18. {
                        covered += 1;
                        if u >= 24. && (v - 32.).abs() * 5. <= (48. - u) * 3. {
                            triangle += 1;
                        }
                    }
                }
            }
            let [r, g, b, _] = CRIMSON.to_be_bytes();
            let blend = |bg: u8, fg: u8| {
                ((bg as u32 * (covered - triangle) + fg as u32 * triangle) / covered.max(1)) as u8
            };
            rgba.extend([
                blend(r, 28),
                blend(g, 32),
                blend(b, 38),
                ((covered * 255 + 8) / 16) as u8,
            ]);
        }
    }
    rgba
}
