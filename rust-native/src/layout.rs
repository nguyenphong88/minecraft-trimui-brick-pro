//! Screen positions and navigation share one logical slot order. Save IDs never move.
pub fn row(i: usize) -> usize {
    (i / 9 + 3) % 4
}
pub fn center(i: usize, width: usize) -> (i32, i32) {
    match i {
        0..=35 => (113 + 36 * (i % 9) as i32, [197, 233, 269, 311][row(i)]),
        36..=39 => (113, 39 + 36 * (i - 36) as i32),
        40 => (257, 147),
        41..=49 => {
            let n = i - 41;
            let (x, y) = if width == 3 { (290, 61) } else { (291, 62) };
            (
                x + if width == 3 { 30 } else { 36 } * (n % 3) as i32,
                y + if width == 3 { 30 } else { 36 } * (n / 3) as i32,
            )
        }
        _ => (403, if width == 3 { 91 } else { 78 }),
    }
}
pub fn allowed(i: usize, width: usize) -> bool {
    i <= 40 || i == 50 || (i < 50 && (i - 41) % 3 < width && (i - 41) / 3 < width)
}
pub fn nav(i: usize, width: usize, dx: i32, dy: i32) -> usize {
    let (a, b) = center(i, width);
    let mut best = None;
    for j in 0..=50 {
        if !allowed(j, width) {
            continue;
        }
        let (u, v) = center(j, width);
        let x = u - a;
        let y = v - b;
        if dx * x <= 0 && dy * y <= 0 {
            continue;
        }
        let (main, cross) = if dx != 0 {
            (x.abs(), y.abs())
        } else {
            (y.abs(), x.abs())
        };
        if cross > main && i < 36 && dx != 0 {
            continue;
        }
        let cost = main * main + cross * cross * 3;
        if best.is_none_or(|(_, c)| cost < c) {
            best = Some((j, cost))
        }
    }
    best.map_or(i, |(j, _)| j)
}
pub fn chest(i: usize, n: usize, dx: i32, dy: i32) -> usize {
    let view = if i < n { i } else { n + (i - n + 27) % 36 };
    let next = (view as i32 + dx + 9 * dy).clamp(0, n as i32 + 35) as usize;
    if next < n {
        next
    } else {
        n + (next - n + 9) % 36
    }
}
pub fn test() {
    for k in [2, 3] {
        let mut seen = vec![0usize];
        let mut p = 0;
        while p < seen.len() {
            for (x, y) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                let j = nav(seen[p], k, x, y);
                assert!(allowed(j, k));
                if !seen.contains(&j) {
                    seen.push(j)
                }
            }
            p += 1;
        }
        assert_eq!(seen.len(), 42 + k * k, "{:?}", seen);
        assert_eq!(nav(0, k, 0, -1), 27);
    }
    for n in [27, 54] {
        assert_eq!(chest(n - 9, n, 0, 1), n + 9);
        assert_eq!(chest(n, n, 0, -1), n + 27);
    }
    println!("V037_NAV_46_51_HOTBAR_CHEST_PASS");
}
