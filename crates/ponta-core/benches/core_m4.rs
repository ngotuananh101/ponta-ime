//! Standalone release benchmark; `cargo test --all-targets` only builds it.
use ponta_core::orthography::analyze;
use ponta_core::unicode::{Normalization, normalize_vietnamese};
use ponta_core::{Engine, Event, InputMethod, Options};
use std::hint::black_box;
use std::time::Instant;

const SAMPLES: usize = 20_000;
const WARMUP: usize = 2_000;
const TELEX: [&str; 6] = [
    "tieengs ",
    "Vieetj ",
    "hoafn ",
    "nguyeenx ",
    "ddawngj ",
    "chuyeenr ",
];
const VNI: [&str; 6] = [
    "tie6ng1 ",
    "Vie6t5 ",
    "hoa2n ",
    "nguye6n4 ",
    "d9a8ng5 ",
    "chuye6n3 ",
];

fn report(name: &str, mut samples: Vec<u128>) {
    let count = samples.len();
    let total: u128 = samples.iter().sum();
    samples.sort_unstable();
    let percentile = |p: usize| samples[(p * count).div_ceil(100) - 1];
    println!(
        "{name:16} n={count:7}  p50={:7} ns  p95={:7} ns  p99={:7} ns  rate={:.0} ops/s",
        percentile(50),
        percentile(95),
        percentile(99),
        count as f64 * 1e9 / total as f64
    );
}

fn text(engine: &mut Engine, input: &str) {
    assert!(input.is_ascii());
    for index in 0..input.len() {
        black_box(
            engine
                .handle(Event::Text(&input[index..index + 1]))
                .unwrap(),
        );
    }
}

fn per_key(method: InputMethod, inputs: [&str; 6]) {
    fn batch(
        engine: &mut Engine,
        inputs: [&str; 6],
        mut handle: impl FnMut(&mut Engine, Event<'_>),
    ) {
        for keys in inputs {
            for index in 0..keys.len() {
                handle(engine, Event::Text(&keys[index..index + 1]));
            }
        }
    }
    let options = Options {
        input_method: method,
        ..Options::default()
    };
    let mut samples = Vec::with_capacity(SAMPLES * 2);
    let mut engine = Engine::new(options);
    for _ in 0..WARMUP.div_ceil(40) {
        batch(&mut engine, inputs, |engine, event| {
            black_box(engine.handle(event).unwrap());
        });
    }
    let keys: usize = inputs.iter().map(|s| s.len()).sum();
    for _ in 0..SAMPLES.div_ceil(keys) {
        batch(&mut engine, inputs, |engine, event| {
            let start = Instant::now();
            black_box(engine.handle(black_box(event)).unwrap());
            samples.push(start.elapsed().as_nanos());
        });
    }
    let label = match method {
        InputMethod::Telex => "telex/key",
        InputMethod::Vni => "vni/key",
    };
    report(label, samples);
    let mut engine = Engine::new(options);
    let loops = (SAMPLES * 10).div_ceil(keys);
    let start = Instant::now();
    for _ in 0..loops {
        batch(&mut engine, inputs, |engine, event| {
            black_box(engine.handle(black_box(event)).unwrap());
        });
    }
    println!(
        "{label:16} batch_keys={} batch_rate={:.0} keys/s",
        keys * loops,
        (keys * loops) as f64 / start.elapsed().as_secs_f64()
    );
}

fn measure<T>(name: &str, count: usize, mut setup: impl FnMut() -> T, operation: impl Fn(&mut T)) {
    let mut samples = Vec::with_capacity(count);
    for index in 0..count + WARMUP.min(count) {
        let mut data = setup();
        let start = Instant::now();
        operation(black_box(&mut data));
        let ns = start.elapsed().as_nanos();
        if index >= WARMUP.min(count) {
            samples.push(ns);
        }
    }
    report(name, samples);
}

fn event(name: &str, input: &str, op: Event<'_>) {
    measure(
        name,
        SAMPLES,
        || {
            let mut engine = Engine::new(Options::default());
            text(&mut engine, input);
            engine
        },
        |engine| {
            black_box(engine.handle(op).unwrap());
        },
    );
}

fn main() {
    // Explicit opt-in: Cargo also invokes custom harnesses during all-target tests.
    if !std::env::args().any(|arg| arg == "--measure") {
        return;
    }
    measure(
        "timer+black_box",
        SAMPLES,
        || (),
        |unit| {
            black_box(unit);
        },
    );
    per_key(InputMethod::Telex, TELEX);
    per_key(InputMethod::Vni, VNI);
    event("tone relocation", "hoaf", Event::Text("n"));
    event("undo", "tieengs", Event::Undo);
    event("backspace", "tieengs", Event::Backspace);
    event("restore raw", "tieengs", Event::RestoreRaw);
    event("commit", "tieengs", Event::Commit);
    let fixture = [
        "tiếng", "Việt", "hoàn", "nguyễn", "đặng", "chuyển", "khoẻ", "quyển",
    ];
    let mut pos = 0;
    measure(
        "orthography",
        SAMPLES,
        || {
            let word = fixture[pos % fixture.len()];
            pos += 1;
            word
        },
        |word| {
            black_box(analyze(black_box(word)));
        },
    );
    measure(
        "normalize",
        SAMPLES,
        || "tie\u{302}\u{301}ng Viê\u{323}t 👩‍🔬",
        |value| {
            black_box(normalize_vietnamese(black_box(value), Normalization::Nfc));
        },
    );
    let long = "b".repeat(256);
    measure(
        "long/256+roll",
        200,
        || Engine::new(Options::default()),
        |engine| {
            text(engine, &long);
            black_box(engine.handle(Event::Text("b")).unwrap());
        },
    );
}
