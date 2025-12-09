fn main() {
    let stdin = std::io::stdin();
    let locs: Vec<[i64;2]> = stdin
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
    let nlocs = locs.len();
        
    let big_area = (0..nlocs - 1)
        .flat_map(move |i| (i + 1..nlocs).map(move |j| (i, j)))
        .map(|(i, j)| {
            let (li, lj) = (locs[i], locs[j]);
            ((li[0] - lj[0]).abs() + 1) * ((li[1] -lj[1]).abs() + 1)
        })
        .max()
        .unwrap();

    println!("{}", big_area);
}
