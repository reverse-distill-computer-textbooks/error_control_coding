//! Extended Hamming (8,4) for accidental bit flips in storage.

fn encode(data: u8) -> u8 {
    let mut w = 0u8;
    for (i, j) in [2, 4, 5, 6].into_iter().enumerate() {
        w |= ((data >> i) & 1) << j;
    }
    for h in [1, 2, 4] {
        let mut parity = 0;
        for i in 0..7 {
            if ((i + 1) & h) != 0 {
                parity ^= (w >> i) & 1;
            }
        }
        w |= parity << (h - 1);
    }
    w | (((w.count_ones() % 2) as u8) << 7)
}

fn decode(w: u8) -> (&'static str, Option<u8>) {
    let mut syndrome = 0;
    for i in 0..7 {
        if (w >> i) & 1 != 0 {
            syndrome ^= i + 1;
        }
    }
    if w.count_ones() % 2 == 1 {
        let bit = if syndrome == 0 { 7 } else { syndrome - 1 };
        ("corrected", Some(w ^ (1 << bit)))
    } else if syndrome != 0 {
        ("double", None)
    } else {
        ("clean", Some(w))
    }
}

fn main() {
    let book: Vec<_> = (0..16).map(encode).collect();
    let min_distance = book.iter().enumerate()
        .flat_map(|(i, &u)| book[i+1..].iter().map(move |&v| (u ^ v).count_ones()))
        .min();
    assert_eq!(min_distance, Some(4));
    let mut counts = [0; 3];
    for &w in &book {
        for mask in 0..=255u8 {
            let n = mask.count_ones() as usize;
            if n > 2 { continue; }
            let received = w ^ mask;
            let nearest_distance = book.iter().map(|&v| (received ^ v).count_ones()).min().unwrap();
            let nearest: Vec<_> = book.iter().copied()
                .filter(|&v| (received ^ v).count_ones() == nearest_distance).collect();
            assert_eq!(nearest_distance as usize, n);
            if n < 2 { assert_eq!(nearest, vec![w]); }
            else { assert!(nearest.contains(&w) && nearest.len() > 1); }
            assert_eq!(decode(received), [("clean", Some(w)), ("corrected", Some(w)), ("double", None)][n]);
            counts[n] += 1;
        }
    }
    assert_eq!(decode(encode(0) ^ 3), ("double", None));
    println!("clean={} single={} double={}", counts[0], counts[1], counts[2]);
    println!("payload=0 xor_mask=0x03 status=double no_data");
}
