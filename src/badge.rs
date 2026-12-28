// Marca de pulso en una baldosa de 32 px. El canal alfa es BGRA.
pub fn pixels() -> [u32; 1024] {
    let mut pixels = [0u32; 1024];
    let points = [
        (3., 17.),
        (9., 17.),
        (13., 7.),
        (18., 25.),
        (22., 14.),
        (25., 17.),
        (29., 17.),
    ];
    for y in 0..32 {
        for x in 0..32 {
            let dx = (x as i32 - 16).abs().saturating_sub(9).max(0);
            let dy = (y as i32 - 16).abs().saturating_sub(9).max(0);
            if dx * dx + dy * dy > 49 {
                continue;
            }
            let mut color = 0xff103547;
            for segment in points.windows(2) {
                let (a, b) = segment[0];
                let (u, v) = (segment[1].0 - a, segment[1].1 - b);
                let (i, j) = (x as f64 - a, y as f64 - b);
                let t = ((i * u + j * v) / (u * u + v * v)).clamp(0., 1.);
                if (i - u * t).powi(2) + (j - v * t).powi(2) < 2.6 {
                    color = 0xff70f2d1;
                }
            }
            pixels[y * 32 + x] = color;
        }
    }
    pixels
}
