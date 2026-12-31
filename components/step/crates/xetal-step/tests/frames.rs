//! A function bound to a name in a body keeps nothing alive (D264):
//! the function holds its own name's frame weakly, so a call's
//! arguments and locals go back when the call ends, whether the
//! function calls itself, another local function calls it, or a
//! debugger's journal is on (where no last use moves it out). The
//! measure is the most bytes live at once over many calls, each given
//! a large argument.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use xetal_arith::Rng;
use xetal_step::Machine;

/// The system allocator, keeping the bytes live now and their peak.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let live = LIVE.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
        PEAK.fetch_max(live, Ordering::Relaxed);
        // SAFETY: forwards to the system allocator unchanged.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        // SAFETY: forwards to the system allocator unchanged.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// One run at a time: the counts are for the whole binary.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// What `src` prints and the most bytes it held over what was live
/// before it, with the debugger's journal on or off.
fn run(src: &str, journal: bool) -> (String, usize) {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let program = xetal_core::lower(src).expect("lowers");
    let mut out = Vec::new();
    let before = LIVE.load(Ordering::Relaxed);
    PEAK.store(before, Ordering::Relaxed);
    let mut machine = Machine::new(&program, &mut out, Rng::seeded(1));
    if journal {
        machine.state().journal = Some(Vec::new());
    }
    machine.finish().expect("runs");
    drop(machine);
    let held = PEAK.load(Ordering::Relaxed) - before;
    (String::from_utf8(out).expect("UTF-8"), held)
}

/// `body` (of a function given `big`, a text of 20 000 characters)
/// called 200 times in a row.
fn calls(body: &str) -> String {
    format!(
        "u:t_est := {{ big ->\n{body}\n}}\n\
         u:l_oop := {{ k ->\n  0 = k ? 0\n  \
         _ := u:t_est (f_ormat k) c_at 20000 r_eshape \"abcdefghij\"\n  \
         u:l_oop k - 1\n}}\n\
         _ := p_rint! f_ormat u:l_oop 200\n"
    )
}

/// The most bytes 200 calls may hold: a few arguments' worth, where
/// keeping every call's argument is over a hundred.
fn few() -> usize {
    let (_, one) = run(&calls("  0"), false);
    4 * one
}

#[test]
fn a_local_function_that_calls_itself_keeps_no_frame() {
    let body = "  g_ := { x -> 0 = x ? 0 ; g_ x - 1 }\n  g_ 3";
    let (out, held) = run(&calls(body), false);
    assert_eq!(out, "0\n");
    assert!(held < few(), "held {held} bytes");
}

#[test]
fn a_local_function_another_one_calls_keeps_no_frame() {
    let body = "  g_ := { x -> x + 1 }\n  h_ := { y -> g_ y }\n  h_ 3";
    let (out, held) = run(&calls(body), false);
    assert_eq!(out, "0\n");
    assert!(held < few(), "held {held} bytes");
}

#[test]
fn a_local_function_keeps_no_frame_under_a_journal() {
    let body = "  g_ := { x -> x + 1 }\n  g_ t_ally big";
    let (out, held) = run(&calls(body), true);
    assert_eq!(out, "0\n");
    assert!(held < few(), "held {held} bytes");
}

#[test]
fn a_function_returned_from_its_body_still_calls_itself() {
    let src = "u:m_ake := { n ->\n  \
               d_own := { x -> 0 = x ? n ; d_own x - 1 }\n  'd_own\n}\n\
               _ := p_rint! f_ormat (u:m_ake 7)_ 5\n";
    assert_eq!(run(src, false).0, "7\n");
    assert_eq!(run(src, true).0, "7\n");
}
