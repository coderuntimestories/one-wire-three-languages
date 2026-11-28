# One Wire Transfer, Three Languages

How much memory does one payment take in **Java**, **Python** and **Rust**, and who cleans it up?

This repo holds the measurement code behind the two-part YouTube series:

- **Part 1:** Java vs Python Memory Management Explained: Garbage Collector vs Reference Counting — *[link]*
- **Part 2:** Rust Memory Explained: Ownership vs Java GC vs Python, and the Leak None of Them Catch — *[link]*

The same `WireTransfer` object (a $25,000 international wire from Alice to Bob's Bolts GmbH) is written in all three languages with the same eight fields and the same data, built to the same state, and measured.

## Results

One wire after step D: status `SUBMITTED`, an FX quote attached, 5 history entries.

| | Java | Python (regular class) | Python (`slots=True`) | Rust |
| --- | --- | --- | --- | --- |
| Bytes reachable from one wire | **576** | **~1,500** | **~1,150** | **370** |
| Separate pieces in memory | 19 objects | 24 objects | 24 objects | 1 struct + 5 heap buffers |
| The transfer object on its own | 56 B | 48 B reported by `getsizeof`, ~145 B real | 96 B | 176 B, no header |
| After the wire is dropped | freed later, by the GC | freed when the count hits 0 | same | heap back to exactly 0 B |

Measured on two machines, with matching results:

| | Windows x64 | Linux x86-64 |
| --- | --- | --- |
| Java (JDK 21, HotSpot, default G1) | 576 B, 19 objects | 576 B, 19 objects |
| Python (CPython 3.13) | 1,542 B / 1,174 B with slots | 1,502 B / 1,134 B with slots |
| Rust (1.97, release) | — | 176 B struct + 194 B heap = 370 B |

## The shared model

Every language stores the same eight logical fields with the same simple types, so the comparison measures the language, not our type choices:

| Field | Meaning | Type |
| --- | --- | --- |
| `id` | transfer number | integer |
| `sender`, `beneficiary` | name + account | a small record holding 2 strings |
| `amountMinor` | amount in US cents (2,500,000 = $25,000.00) | integer |
| `currency` | USD | enum |
| `status` | where the wire is | enum |
| `fxQuote` | quote id, target currency, rate in millionths, expiry in epoch ms | small record, optional |
| `history` | list of (status, epoch ms) | list |

Real payment systems often use decimal types (`BigDecimal`, `decimal.Decimal`, `rust_decimal`). Integer cents are a teaching choice to keep the comparison fair, not a recommendation.

## Run it yourself

**Java** (JDK 17 or newer):

```bash
bash java/run.sh
```

Uses the JDK's built-in `Instrumentation.getObjectSize` through a tiny Java agent, walking every object reachable from one wire. Shared enum constants are skipped. A second check measures the heap growth for 100,000 wires.

**Python** (CPython 3.11 or newer):

```bash
python3 python/model.py
```

Uses `tracemalloc` while building 100,000 wires, for both a regular `@dataclass` and `@dataclass(slots=True)`.

**Rust** (1.80 or newer):

```bash
cd rust && cargo run --release
```

Uses `std::mem::size_of` plus a counting global allocator that tracks every heap byte, before the wire is built, while it's alive, and after it's dropped.

## Read the numbers carefully

- **Memory only.** Nothing here measures speed, throughput or garbage-collector pauses. Don't read it as a performance ranking.
- **Versions and platforms matter.** Object layout is a HotSpot detail, not part of the Java language; JDK 25 with `-XX:+UseCompactObjectHeaders` gives 552 B instead of 576. CPython's attribute storage changed in 3.11, 3.12 and 3.13. Rust doesn't promise a field layout unless you ask for `#[repr(C)]`.
- **Different tools measure slightly different things.** `tracemalloc` counts requested sizes, not allocator rounding. The Rust allocator counter counts requested bytes, not the system allocator's own overhead.
- **Teaching code.** This is not a payment implementation.

## License

MIT. See [LICENSE](LICENSE).
