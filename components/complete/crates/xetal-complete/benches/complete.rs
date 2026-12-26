//! The performance targets of docs/completion-design.md section 5,
//! measured: T0 on a 5000-line buffer under 5 ms; T2 from a warm index
//! under 20 ms; a cold index of the standard libraries and a directory
//! of 100 libraries under 500 ms. Run with `cargo bench`; it prints each
//! time and fails when one is over its target.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use xetal_complete::{Context, complete};
use xetal_complete_index::Index;

fn library(name: &str) -> Option<String> {
    xetal_libs::standard(name).map(String::from)
}

/// The best of `runs` runs of `f`.
fn best(runs: usize, mut f: impl FnMut()) -> Duration {
    (0..runs)
        .map(|_| {
            let t = Instant::now();
            f();
            t.elapsed()
        })
        .min()
        .unwrap_or_default()
}

fn report(what: &str, took: Duration, target: Duration) -> bool {
    let ok = took <= target;
    println!(
        "{what}: {took:?} (target {target:?}) {}",
        if ok { "ok" } else { "OVER" }
    );
    ok
}

fn main() {
    let dir = std::env::temp_dir().join(format!("xetal-bench-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for i in 0..100 {
        let body: String = (0..20)
            .map(|k| format!("## Export {k}.\nl:f_{i}x{k} := {{ _r + {k} }}\n"))
            .collect();
        std::fs::write(dir.join(format!("Lib{i}.xtl")), body).unwrap();
    }
    let buffer: String = (0..5000)
        .map(|i| format!("u:v_{i} := r_ange {i}\n"))
        .collect();
    let text = format!("{buffer}r_a");
    let cold = best(5, || drop(Index::build(&[PathBuf::from(&dir)])));
    let index = Index::build(&[PathBuf::from(&dir)]);
    let ctx = |index| Context {
        files: &[],
        library: &library,
        session: "",
        history: &[],
        index,
        buffers: &[],
    };
    let t0 = best(20, || drop(complete(&text, text.len(), &ctx(None))));
    let t2 = best(20, || drop(complete(&text, text.len(), &ctx(Some(&index)))));
    let warm = best(20, || {
        let mut i = index.clone();
        i.refresh();
    });
    let all = [
        report("T0, 5000 lines", t0, Duration::from_millis(5)),
        report("T2, warm index", t2, Duration::from_millis(20)),
        report(
            "index refresh, nothing changed",
            warm,
            Duration::from_millis(20),
        ),
        report(
            "cold index, standard + 100 libraries",
            cold,
            Duration::from_millis(500),
        ),
    ];
    let _ = std::fs::remove_dir_all(&dir);
    assert!(all.iter().all(|ok| *ok), "a target was missed");
}
