//! Writes the raw output of the app's random generator ([`stat_core::rng::Rng`],
//! SplitMix64) to standard output as little-endian 64-bit words, for outside
//! test batteries such as PractRand (`validation/tools/rng-battery.sh`):
//!
//! ```text
//! cargo run --release -p stat-core --example rng_stream -- 20261218 | RNG_test stdin64
//! ```
//!
//! The argument is the seed (default 0). Output stops when the reader closes
//! the pipe.

use std::io::Write;

use stat_core::rng::Rng;

fn main() {
    let seed = std::env::args().nth(1).map_or(0, |s| s.parse().expect("seed must be a whole number"));
    let mut rng = Rng::new(seed);
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::with_capacity(1 << 20, stdout.lock());
    let mut block = vec![0u8; 1 << 16];
    loop {
        for chunk in block.chunks_exact_mut(8) {
            chunk.copy_from_slice(&rng.next_u64().to_le_bytes());
        }
        if out.write_all(&block).is_err() {
            return;
        }
    }
}
