fn main() {
    let stdin = std::io::stdin();
    let reds: Vec<[i64;2]> = stdin
        .lines()
        .map(|l| {
            let mut result = [0i64; 2];
            let l = l.unwrap();
            let fields = l
                .split(',')
                .map(|f| f.parse().unwrap())
                .enumerate();
            for (i, v) in fields {
                result[i] = v;
            }
            result
        })
        .collect();
    let nreds = reds.len();
        
    let segments: Vec<([i64; 2], [i64; 2])> = reds
        .iter()
        .cloned()
        .zip(reds[1..].iter().cloned().chain(std::iter::once(reds[0])))
        .collect();

    let mut across: Vec<([i64; 2], [i64; 2])> = segments
        .iter()
        .filter_map(|&([r0, c0], [r1, c1])| {
            if c0 == c1 {
                Some(([r0.min(r1), c0], [r0.max(r1), c0]))
            } else {
                None
            }
        })
        .collect();
    across.sort_by_key(|&v| v.0[1]);

    let mut down: Vec<([i64; 2], [i64; 2])> = segments
        .iter()
        .filter_map(|&([r0, c0], [r1, c1])| {
            if r0 == r1 {
                Some(([r0, c0.min(c1)], [r0, c0.max(c1)]))
            } else {
                None
            }
        })
        .collect();
    down.sort_by_key(|&v| v.0[0]);

    let big_area = (0..nreds - 1)
        .flat_map(move |i| (i + 1..nreds).map(move |j| (i, j)))
        .map(|(i, j)| {
            let (li, lj) = (reds[i], reds[j]);
            ((li[0] - lj[0]).abs() + 1) * ((li[1] -lj[1]).abs() + 1)
        })
        .max()
        .unwrap();

    println!("{}", big_area);
}
