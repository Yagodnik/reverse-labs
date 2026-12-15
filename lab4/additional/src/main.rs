use std::env;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::Instant;

const ITERATIONS: u64 = 200_000_000;

#[repr(C)]
struct AdjacentCounters {
    c1: AtomicU64,
    c2: AtomicU64,
}

#[repr(align(64))]
struct PaddedCounter {
    value: AtomicU64,
}

struct PaddedCounters {
    c1: PaddedCounter,
    c2: PaddedCounter,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let use_padded = args.len() > 1 && args[1] == "padded";

    let start = Instant::now();

    if use_padded {
        let counters = PaddedCounters {
            c1: PaddedCounter {
                value: AtomicU64::new(0),
            },
            c2: PaddedCounter {
                value: AtomicU64::new(0),
            },
        };

        thread::scope(|s| {
            s.spawn(|| {
                for _ in 0..ITERATIONS {
                    counters.c1.value.fetch_add(1, Ordering::Relaxed);
                }
            });

            s.spawn(|| {
                for _ in 0..ITERATIONS {
                    counters.c2.value.fetch_add(1, Ordering::Relaxed);
                }
            });
        });
    } else {
        let counters = AdjacentCounters {
            c1: AtomicU64::new(0),
            c2: AtomicU64::new(0),
        };

        thread::scope(|s| {
            s.spawn(|| {
                for _ in 0..ITERATIONS {
                    counters.c1.fetch_add(1, Ordering::Relaxed);
                }
            });

            s.spawn(|| {
                for _ in 0..ITERATIONS {
                    counters.c2.fetch_add(1, Ordering::Relaxed);
                }
            });
        });
    }

    let duration = start.elapsed();
    println!("Time: {:.2} ms", duration.as_secs_f64() * 1000.0);
}
