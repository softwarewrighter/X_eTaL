//! Arrays changed in place when nothing else holds them (DS3, X1): the
//! values are those of copying. Random programs amend and push from any
//! earlier version, keep every version and print them all; the output
//! must be a model's, and the same with a journal on (a debugger's run,
//! where nothing moves). And the cost: bytes allocated per write stay
//! flat as the array grows.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use proptest::prelude::*;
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

/// What `src` prints, with the debugger's journal on or off.
fn run(src: &str, journal: bool) -> String {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let program = xetal_core::lower(src).expect("lowers");
    let mut out = Vec::new();
    let mut machine = Machine::new(&program, &mut out, Rng::seeded(1));
    if journal {
        machine.state().journal = Some(Vec::new());
    }
    machine.finish().expect("runs");
    drop(machine);
    String::from_utf8(out).expect("UTF-8")
}

/// One version made from an earlier one: write `x` at `at` (taken
/// modulo its length, 1-origin), or push `x`.
#[derive(Debug, Clone)]
struct Op {
    from: usize,
    push: bool,
    at: usize,
    x: i64,
}

/// The program: versions made inside a function (so they are locals
/// that can move), then every version printed; and the model's output.
fn program(ops: &[Op]) -> (String, String) {
    let mut model = vec![vec![1i64, 2, 3]];
    let mut lines = vec!["u:r_un := { v0 ->".to_string()];
    for (k, op) in ops.iter().enumerate() {
        let from = op.from % model.len();
        let mut v = model[from].clone();
        let rhs = if op.push {
            v.push(op.x);
            format!("v{from} c_at {}", op.x)
        } else {
            let at = op.at % v.len();
            v[at] = op.x;
            format!("v{from} a_mend ({}, {})", at + 1, op.x)
        };
        lines.push(format!("  v{} := {rhs}", k + 1));
        model.push(v);
    }
    let all: Vec<String> = (0..model.len()).map(|k| format!("v{k}")).collect();
    lines.push(format!("  {}", all.join(" c_at ")));
    lines.push("}".to_string());
    lines.push("u:r_un 1 2 3".to_string());
    let printed: Vec<String> = model.concat().iter().map(i64::to_string).collect();
    (lines.join("\n"), printed.join(" ") + "\n")
}

fn op() -> impl Strategy<Value = Op> {
    (0usize..8, any::<bool>(), 0usize..8, 0i64..100).prop_map(|(from, push, at, x)| Op {
        from,
        push,
        at,
        x,
    })
}

proptest! {
    #[test]
    fn every_version_keeps_its_value(ops in prop::collection::vec(op(), 1..8)) {
        let (src, expected) = program(&ops);
        prop_assert_eq!(&run(&src, false), &expected, "{}", src);
        prop_assert_eq!(&run(&src, true), &expected, "{}", src);
    }
}

/// A `!` variable updated from itself, with an old value kept in a
/// local and an alias: both still see what they saw.
#[test]
fn a_changing_variable_leaves_old_values_alone() {
    let src = "# lint: allow global-mutable
h:w! := 1 2 3
u:s_et := { (i, x) -> h:w! := h:w! a_mend (i, x) }
u:t_ry := { @ ->
  old := h:w!
  _ := u:s_et (1, 9)
  h:w! := h:w! c_at 4
  old c_at h:w!
}
u:t_ry @";
    assert_eq!(run(src, false), "1 2 3 9 2 3 4\n");
}

/// A write that fails leaves the variable as it was.
#[test]
fn a_failed_update_changes_nothing() {
    let src = "# lint: allow global-mutable
h:w! := 1 2 3
_ := '{ @ -> h:w! := h:w! a_mend (7, 0) } []T_RAP '{ e -> []R_ECOVER 0 }
h:w!";
    assert_eq!(run(src, false), "1 2 3\n");
}

/// Bytes allocated by `src`'s run (with the lock held throughout, so
/// no other test's allocations are counted).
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

/// Bytes per write or push, from runs of `n` and `2n` of them: copying
/// costs the whole array each time (over a hundred kilobytes at 4000), in place a
/// small constant.
fn per_write(make: impl Fn(usize) -> String, n: usize) -> usize {
    (bytes(&make(2 * n)) - bytes(&make(n))) / n
}

#[test]
fn a_write_costs_the_same_however_long_the_array() {
    let pushes = |n| {
        format!(
            "u:f_ill := {{ (s, k) -> k = 0 ? s; u:f_ill (s c_at k, k - 1) }}\nt_ally u:f_ill (0 t_ake 0, {n})"
        )
    };
    let writes = |n| {
        format!(
            "u:w_rite := {{ (s, k) -> k = 0 ? s; u:w_rite (s a_mend (k, k), k - 1) }}\nt_ally u:w_rite ({n} r_eshape 0, {n})"
        )
    };
    let updates = |n| {
        format!(
            "# lint: allow global-mutable\nh:w! := {n} r_eshape 0\nu:l_oop := {{ k -> k = 0 ? 0; h:w! := h:w! a_mend (k, 7); u:l_oop k - 1 }}\nu:l_oop {n}"
        )
    };
    for (what, make) in [
        ("push", &pushes as &dyn Fn(usize) -> String),
        ("a_mend", &writes),
        ("x! a_mend", &updates),
    ] {
        let (small, large) = (per_write(make, 1000), per_write(make, 4000));
        assert!(large < 4000, "{what}: {large} bytes a write at 4000");
        assert!(
            large < small + small / 2 + 200,
            "{what}: {small} then {large} bytes a write"
        );
    }
}
