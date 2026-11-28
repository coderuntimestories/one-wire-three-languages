#![allow(dead_code)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { LIVE.fetch_add(l.size(), Relaxed); CALLS.fetch_add(1, Relaxed); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { LIVE.fetch_sub(l.size(), Relaxed); unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { LIVE.fetch_add(n, Relaxed); LIVE.fetch_sub(l.size(), Relaxed); CALLS.fetch_add(1, Relaxed); unsafe { System.realloc(p, l, n) } }
}
#[global_allocator] static A: Counting = Counting;
#[derive(Clone, Copy, Debug, PartialEq)] enum Currency { Usd, Eur }
#[derive(Clone, Copy, Debug, PartialEq)] enum Status { Received, LimitsChecked, Screened, FxBooked, Submitted, Pending, Settled, Rejected }
#[derive(Clone, Debug)] struct Party { name: String, account: String }
#[derive(Clone, Copy, Debug)] struct FxQuote { quote_id: u64, target: Currency, rate_micros: i64, expires_at_millis: i64 }
#[derive(Clone, Copy, Debug)] struct StatusChange { status: Status, at_millis: i64 }
#[derive(Clone, Debug)] struct WireTransfer { id: u64, sender: Party, beneficiary: Party, amount_minor: i64, currency: Currency, status: Status, fx_quote: Option<FxQuote>, history: Vec<StatusChange> }
impl WireTransfer { fn record(&mut self, s: Status, now: i64) { self.status = s; self.history.push(StatusChange { status: s, at_millis: now }); } }
fn build(n: u64, line: &str) -> WireTransfer {
    let f: Vec<&str> = line.split('|').collect();
    let mut t = WireTransfer { id: n, sender: Party { name: f[0].to_string(), account: f[1].to_string() },
        beneficiary: Party { name: f[2].to_string(), account: f[3].to_string() }, amount_minor: 2_500_000,
        currency: Currency::Usd, status: Status::Received, fx_quote: None, history: Vec::new() };
    let now = 1_764_000_000_000i64;
    t.record(Status::Received, now); t.record(Status::LimitsChecked, now+1); t.record(Status::Screened, now+2);
    t.fx_quote = Some(FxQuote { quote_id: n, target: Currency::Eur, rate_micros: 923_400, expires_at_millis: now + 600_000 });
    t.record(Status::FxBooked, now+3); t.record(Status::Submitted, now+4); t
}
fn main() {
    use std::mem::size_of;
    let line = String::from("Alice Example|ACC-12345678901|Bob's Bolts GmbH|DE89370400440532013000");
    println!("RUST model: WireTransfer {} B, Option<FxQuote> {} B, FxQuote {} B, StatusChange {} B, Party {} B",
        size_of::<WireTransfer>(), size_of::<Option<FxQuote>>(), size_of::<FxQuote>(), size_of::<StatusChange>(), size_of::<Party>());
    let (b, c) = (LIVE.load(Relaxed), CALLS.load(Relaxed));
    let t = build(1, &line);
    let held = LIVE.load(Relaxed) - b;
    // build() also allocates and frees the temporary Vec<&str> from split; count calls net of that by measuring held bytes
    println!("  heap held by one wire: {} B; alloc+realloc calls during build (incl. temp split Vec): {}; history cap {}", held, CALLS.load(Relaxed) - c, t.history.capacity());
    drop(t);
    println!("  after drop: {} B", LIVE.load(Relaxed) - b);
    println!("  total per wire: {} B", size_of::<WireTransfer>() + held);
}
