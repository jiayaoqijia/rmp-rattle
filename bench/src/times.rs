// Copyright 2026 The rmp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn measure(data: &[u8]) {
    let mut best = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..1000000 {
            black_box(crate::parse(black_box(data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} bytes, {} ns per 1000 string reads", data.len(), best / 1000);
}

pub fn all() {
    for size in [10usize, 128, 2048] {
        let mut data = vec![b'x'; size];
        data[0] = 0xe2;
        data[1] = 0x82;
        data[2] = 0xac;
        let mut input = Vec::new();
        if size < 32 {
            input.push(160 + size as u8);
        } else if size < 256 {
            input.extend_from_slice(&[217, size as u8]);
        } else {
            input.push(218);
            input.extend_from_slice(&(size as u16).to_be_bytes());
        }
        input.extend_from_slice(&data);
        measure(&input);
    }
}
