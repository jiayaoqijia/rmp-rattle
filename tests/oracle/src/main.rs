// Copyright 2026 The rmp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use rmp::{decode as d, encode as e};
use std::io::{BufWriter, Write};

fn reference(k: u8, input: &[u8]) -> Option<(u32, usize, Vec<u8>)> {
    let mut rest = input;
    let mut wire = Vec::new();
    let n = match k {
        0 => d::read_map_len(&mut rest).ok()?,
        1 => d::read_array_len(&mut rest).ok()?,
        2 => d::read_str_len(&mut rest).ok()?,
        3 => d::read_bin_len(&mut rest).ok()?,
        4 => {
            let n = d::read_bin_len(&mut rest).ok()?;
            let (body, tail) = rest.split_at_checked(n as usize)?;
            e::write_bin(&mut wire, body).unwrap();
            rest = tail;
            n
        }
        _ => {
            let (text, tail) = d::read_str_from_slice(input).ok()?;
            e::write_str(&mut wire, text).unwrap();
            rest = tail;
            text.len() as u32
        }
    };
    match k {
        0 => { e::write_map_len(&mut wire, n).unwrap(); }
        1 => { e::write_array_len(&mut wire, n).unwrap(); }
        2 => { e::write_str_len(&mut wire, n).unwrap(); }
        3 => { e::write_bin_len(&mut wire, n).unwrap(); }
        _ => (),
    }
    Some((n, input.len() - rest.len(), wire))
}

fn main() {
    let file = std::fs::File::create(std::env::args_os().nth(1).unwrap()).unwrap();
    let mut file = BufWriter::new(file);
    let (mut count, mut accepted) = (0, 0);
    let mut case = |k: u8, input: &[u8]| {
        count += 1;
        file.write_all(&[k]).unwrap();
        file.write_all(&(input.len() as u32).to_be_bytes()).unwrap();
        file.write_all(input).unwrap();
        if let Some((n, used, wire)) = reference(k, input) {
            accepted += 1;
            file.write_all(&(used as u32).to_be_bytes()).unwrap();
            file.write_all(&n.to_be_bytes()).unwrap();
            file.write_all(&(wire.len() as u32).to_be_bytes()).unwrap();
            file.write_all(&wire).unwrap();
        } else {
            file.write_all(&[0; 4]).unwrap();
        }
    };
    for k in 0..6 {
        case(k, &[]);
        for m in 0..=255 {
            for size in 1..=7 {
                case(k, &[m, 0, 0, 0, 1, 0xfe, 0x2a][..size]);
            }
        }
    }
    for (k, marker) in [(0, 222), (1, 220), (2, 218), (3, 197)] {
        for n in 0..=u16::MAX {
            let [a, b] = n.to_be_bytes();
            case(k, &[marker, a, b, 0, 0xff]);
        }
        for n in [0u32, 1, 15, 16, 31, 32, 255, 256, 65535, 65536, u32::MAX-1, u32::MAX] {
            let [a, b, c, d] = n.to_be_bytes();
            case(k, &[marker + 1, a, b, c, d, 0xfe]);
        }
        let mut x = 1u32;
        for _ in 0..4096 {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            let [a, b, c, d] = x.to_be_bytes();
            case(k, &[marker + 1, a, b, c, d, 0xfe]);
        }
    }
    for m in 0..=255 {
        case(2, &[217, m]);
        case(3, &[196, m]);
        case(4, &[196, 1, m, 0x80]);
        case(5, &[161, m, 0x80]);
    }
    for n in 0..=u16::MAX {
        let [a, b] = n.to_be_bytes();
        case(5, &[162, a, b, 0x80]);
    }
    for text in ["香", "🌈", "a\0é", "MessagePack", "🧪🚲🗻"] {
        let mut input = Vec::new();
        e::write_str(&mut input, text).unwrap();
        input.push(0xff);
        for i in 0..=input.len() { case(5, &input[..i]); }
    }
    for n in [0usize, 1, 15, 16, 31, 32, 255, 256, 65535, 65536, 70000] {
        let mut bin = Vec::new();
        e::write_bin(&mut bin, &(0..n).map(|b| b as u8).collect::<Vec<_>>()).unwrap();
        let mut text = Vec::new();
        e::write_str(&mut text, &"x".repeat(n)).unwrap();
        for (k, mut input) in [(4, bin), (5, text)] {
            case(k, &input[..input.len()-1]);
            case(k, &input);
            input.extend([0, 0xff, 0x7f]);
            case(k, &input);
        }
    }
    file.flush().unwrap();
    println!("{count} cases, {accepted} accepted, {} rejected", count - accepted);
}
