// Copyright 2026 The rmp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use rmp::*;

fn number(bytes: &[u8], pos: &mut usize) -> usize {
    let i = *pos;
    *pos += 4;
    u32::from_be_bytes([bytes[i], bytes[i+1], bytes[i+2], bytes[i+3]]) as usize
}

fn check(k: u8, input: &[u8], used: usize, n: usize, wire: &[u8]) {
    if k == 4 {
        let result = read_bin(input);
        assert!(result.is_some() == (used != 0));
        if let Some((body, tail)) = result {
            assert!(body == &input[used-n..used] && tail == &input[used..]);
            assert!(write_bin(body).unwrap().as_slice() == wire);
        }
        return;
    }
    if k == 5 {
        let result = read_str_from_slice(input);
        assert!(result.is_some() == (used != 0));
        if let Some((text, tail)) = result {
            assert!(text.as_bytes() == &input[used-n..used] && tail == &input[used..]);
            assert!(write_str(text).unwrap().as_slice() == wire);
        }
        return;
    }
    let result = match k {
        0 => read_map_len(input),
        1 => read_array_len(input),
        2 => read_str_len(input),
        _ => read_bin_len(input),
    };
    assert!(result.is_some() == (used != 0));
    if let Some((count, tail)) = result {
        assert!(count as usize == n && tail == &input[used..]);
        let encoded = match k {
            0 => write_map_len(count),
            1 => write_array_len(count),
            2 => write_str_len(count),
            _ => write_bin_len(count),
        };
        assert!(encoded.as_slice() == wire);
    }
}

fn main() {
    let file = std::env::args().nth(1).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    let mut passed = 0;
    let mut pos = 0;
    while pos < bytes.len() {
        let k = bytes[pos];
        pos += 1;
        let size = number(&bytes, &mut pos);
        let input = &bytes[pos..pos + size];
        pos += size;
        let used = number(&bytes, &mut pos);
        if used == 0 {
            check(k, input, 0, 0, &[]);
        } else {
            let n = number(&bytes, &mut pos);
            let encoded_size = number(&bytes, &mut pos);
            check(k, input, used, n, &bytes[pos..pos + encoded_size]);
            pos += encoded_size;
        }
        passed += 1;
    }
    assert!(passed == 356009);
    println!("vector_test: {} passed, 0 failed", passed);
}
