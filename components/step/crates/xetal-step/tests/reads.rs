//! Reading one item of a stored array costs one item (DS4, E11): the
//! built-ins share the array they read instead of copying it, so the
//! bytes allocated per read stay flat as the array grows, whatever made
//! it (`a_mend`, `g_rade`, arithmetic) and whichever read (`s_elect`,
//! `f_irst`, a few items at once), through a `d_rop` or `t_ake` view
//! too (step 265). Joining arrays (`c_at`, `e_nlist`) copies each item
//! once.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use xetal_arith::Rng;
use xetal_step::Machine;

/// The system allocator, counting the bytes it gives.
struct Counting;

static BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        BYTES.fetch_add(layout.size(), Ordering::Relaxed);
        // SAFETY: forwards to the system allocator unchanged.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwards to the system allocator unchanged.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// One run at a time: the allocation count is for the whole binary.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Bytes allocated by `src`'s run.
fn bytes(src: &str) -> usize {
    let program = xetal_core::lower(src).expect("lowers");
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let mut out = Vec::new();
    let before = BYTES.load(Ordering::Relaxed);
    Machine::new(&program, &mut out, Rng::seeded(1))
        .finish()
        .expect("runs");
    BYTES.load(Ordering::Relaxed) - before
}

/// The program: `p` made by `make` with `n` items, then `r` reads of
/// it by `read` (an expression in the position `k`) in a loop.
fn program(make: &str, read: &str, n: usize, r: usize) -> String {
    let p = make.replace('N', &n.to_string());
    let read = read.replace('K', "(1 + k m_od 100)");
    format!(
        "p := {p}\nu:r_ec := {{ (k, t) -> k = 0 ? t; u:r_ec (k - 1, t + f_irst {read}) }}\nu:r_ec ({r}, 0)"
    )
}

/// Bytes per read of an array of `n` items, from runs of 500 and 1000
/// reads: copying costs the whole array each time, sharing a constant.
fn per_read(make: &str, read: &str, n: usize) -> usize {
    (bytes(&program(make, read, n, 1000)) - bytes(&program(make, read, n, 500))) / 500
}

#[test]
fn a_read_costs_the_same_however_long_the_array() {
    let makes = [
        "(r_ange N) a_mend (1, 5)",
        "g_rade r_ange N",
        "(1 + 7 * r_ange N) m_od N",
    ];
    let reads = [
        "K s_elect p",
        "p",
        "(K c_at 1 + K) s_elect p",
        "K d_rop p",
        "K s_elect K d_rop p",
        "(n_eg K) t_ake K d_rop p",
        "K t_ake p",
    ];
    for make in makes {
        for read in reads {
            let (small, large) = (per_read(make, read, 1000), per_read(make, read, 16000));
            assert!(
                large < 8000,
                "{make} / {read}: {large} bytes a read at 16000"
            );
            assert!(
                large < small + small / 2 + 200,
                "{make} / {read}: {small} then {large} bytes a read"
            );
        }
    }
}

/// Bytes allocated per item joined, beyond what the reads around the
/// join cost, from arrays of 1000 and 17000 items; each join gives
/// twice the array's items.
fn per_joined(read: &str) -> usize {
    let make = "(1 + 7 * r_ange N) m_od N";
    (per_read(make, read, 17000) - per_read(make, read, 1000)) / 32000
}

#[test]
fn joining_copies_each_item_once() {
    let item = size_of::<xetal_value::Value>();
    let joins = ["p c_at p", "e_nlist (e_nclose p) c_at e_nclose p"];
    for join in joins {
        let bytes = per_joined(&format!("({join})"));
        assert!(
            bytes <= item + item / 4,
            "{join}: {bytes} bytes an item joined, an item is {item}"
        );
    }
}
