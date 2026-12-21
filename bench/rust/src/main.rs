// Copyright 2026 The rmp-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

fn parse(data: &[u8]) -> &str {
    rmp::decode::read_str_from_slice(data).unwrap().0
}

fn main() {
    times::all();
}
