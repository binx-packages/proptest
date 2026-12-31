// The same work as speed.bx, with the crate proptest.
use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm, TestCaseError, TestError, TestRng, TestRunner};
use std::time::Instant;

const CASES: u32 = 100_000;

fn runner(seed: u8) -> TestRunner {
    let config = Config { cases: CASES, failure_persistence: None, max_shrink_iters: 1_000_000, ..Config::default() };
    TestRunner::new_with_rng(config, TestRng::from_seed(RngAlgorithm::ChaCha, &[seed; 32]))
}

fn per_case<S: Strategy>(what: &str, s: S, rule: impl Fn(S::Value) -> bool) {
    let start = Instant::now();
    runner(1)
        .run(&s, |v| if rule(v) { Ok(()) } else { Err(TestCaseError::fail("no")) })
        .unwrap_or_else(|_| panic!("broken"));
    println!("{what} (ns an input)|Rust|{}|0", start.elapsed().as_nanos() / CASES as u128);
}

fn smallest<S: Strategy>(what: &str, wanted: &str, s: S, rule: impl Fn(&S::Value) -> bool)
where
    S::Value: std::fmt::Debug,
{
    let mut right = 0;
    let start = Instant::now();
    for seed in 0..20 {
        let r = runner(seed).run(&s, |v| if rule(&v) { Ok(()) } else { Err(TestCaseError::fail("no")) });
        if let Err(TestError::Fail(_, v)) = r {
            if format!("{v:?}") == wanted {
                right += 1;
            }
        }
    }
    println!("{what} (µs a mistake)|Rust|{}|{right}", start.elapsed().as_micros() / 20);
}

fn main() {
    // A panic isn't what is measured: the rules give a failure.
    let numbers = || prop::collection::vec(0i64..=1_000_000, 0..=50);
    per_case("two numbers", (0i64..=1_000_000, 0i64..=1_000_000), |(a, b)| a + b == b + a);
    per_case("a list of up to 50 numbers, sorted", numbers(), |list| {
        let mut once = list.clone();
        once.sort();
        let mut twice = once.clone();
        twice.sort();
        once.len() == list.len() && twice == once
    });
    per_case("a text of up to 50 letters", prop::collection::vec(any::<char>(), 0..=50), |letters| {
        let text: String = letters.into_iter().collect();
        text.as_bytes().len() == text.len()
    });

    smallest("a number that is too large", "1001", 0i64..=1_000_000, |n| *n <= 1_000);
    smallest("a list with a number that is too large", "[1001]", numbers(), |l| l.iter().all(|n| *n <= 1_000));
    smallest("the same number twice in a list", "[0, 0]", prop::collection::vec(0i64..=1_000, 0..=50), |l| {
        let mut once = l.clone();
        once.sort();
        once.windows(2).all(|w| w[0] != w[1])
    });
}
