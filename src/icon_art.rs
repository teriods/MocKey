//! Icon của MộcKey, vẽ bằng toán để nét ở mọi kích thước. Dùng chung cho khay hệ thống
//! (lúc chạy) và biểu tượng của tệp exe (lúc build).

type Segment = ((f32, f32), (f32, f32));

const LETTER_V: &[Segment] = &[((0.27, 0.27), (0.5, 0.74)), ((0.73, 0.27), (0.5, 0.74))];
const LETTER_E: &[Segment] = &[
    ((0.35, 0.27), (0.35, 0.73)),
    ((0.35, 0.27), (0.67, 0.27)),
    ((0.35, 0.5), (0.62, 0.5)),
    ((0.35, 0.73), (0.67, 0.73)),
];

const WOOD: [f32; 3] = [122.0, 62.0, 29.0];
const SLATE: [f32; 3] = [71.0, 85.0, 105.0];
const CREAM: [f32; 3] = [255.0, 244.0, 222.0];

fn distance(p: (f32, f32), (a, b): Segment) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    ((p.0 - a.0 - t * dx).powi(2) + (p.1 - a.1 - t * dy).powi(2)).sqrt()
}

fn inside_tile(p: (f32, f32)) -> bool {
    const HALF: f32 = 0.48;
    const RADIUS: f32 = 0.2;
    let dx = ((p.0 - 0.5).abs() - (HALF - RADIUS)).max(0.0);
    let dy = ((p.1 - 0.5).abs() - (HALF - RADIUS)).max(0.0);
    dx * dx + dy * dy <= RADIUS * RADIUS
}

/// Trả về `size * size` điểm BGRA (alpha chưa nhân trước), từ trên xuống.
pub fn render(size: usize, vietnamese: bool) -> Vec<u8> {
    const SUB: usize = 6;
    let (letter, tile) = if vietnamese { (LETTER_V, WOOD) } else { (LETTER_E, SLATE) };
    let mut out = Vec::with_capacity(size * size * 4);
    for i in 0..size * size {
        let (x, y) = (i % size, i / size);
        let mut color = [0.0f32; 3];
        let mut hits = 0.0f32;
        for s in 0..SUB * SUB {
            let at = |cell: usize, sub: usize| {
                (cell as f32 + (sub as f32 + 0.5) / SUB as f32) / size as f32
            };
            let p = (at(x, s % SUB), at(y, s / SUB));
            if !inside_tile(p) {
                continue;
            }
            hits += 1.0;
            let ink = letter.iter().any(|seg| distance(p, *seg) < 0.082);
            let src = if ink { CREAM } else { tile };
            for (c, v) in color.iter_mut().zip(src) {
                *c += v;
            }
        }
        let n = hits.max(1.0);
        let [r, g, b] = color.map(|c| (c / n).round() as u8);
        let a = (hits / (SUB * SUB) as f32 * 255.0).round() as u8;
        out.extend([b, g, r, a]);
    }
    out
}
