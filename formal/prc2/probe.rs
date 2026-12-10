fn main() {
    for n in 0u8..=255 { println!("u8\t{}\t{}", n, n.to_string()); }
    for n in (0i64..=4196).chain([4197, 9999, 10000, i64::MAX-1, i64::MAX]) { println!("i64\t{}\t{}", n, n.to_string()); }
}
