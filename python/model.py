import sys, tracemalloc, time, gc
from dataclasses import dataclass, field
from enum import Enum
class Currency(Enum):
    USD="USD"; EUR="EUR"
class Status(Enum):
    RECEIVED=1; LIMITS_CHECKED=2; SCREENED=3; FX_BOOKED=4; SUBMITTED=5; PENDING=6; SETTLED=7; REJECTED=8
def make(slots):
    @dataclass(slots=slots)
    class Party:
        name: str; account: str
    @dataclass(slots=slots)
    class FxQuote:
        quote_id: int; target: Currency; rate_micros: int; expires_at_millis: int
    @dataclass(slots=slots)
    class StatusChange:
        status: Status; at_millis: int
    @dataclass(slots=slots)
    class WireTransfer:
        id: int; sender: Party; beneficiary: Party; amount_minor: int; currency: Currency; status: Status
        fx_quote: FxQuote | None = None
        history: list = field(default_factory=list)
        def record(self, s, now):
            self.status = s; self.history.append(StatusChange(s, now))
    def build(n):
        f = "Alice Example|ACC-12345678901|Bob's Bolts GmbH|DE89370400440532013000".split("|")
        t = WireTransfer(n + 10**12, Party(f[0], f[1]), Party(f[2], f[3]), 2_500_000, Currency.USD, Status.RECEIVED)
        now = time.time_ns() // 1_000_000
        t.record(Status.RECEIVED, now); t.record(Status.LIMITS_CHECKED, now+1); t.record(Status.SCREENED, now+2)
        t.fx_quote = FxQuote(n + 10**12, Currency.EUR, 923_400, now + 600_000); t.record(Status.FX_BOOKED, now+3)
        t.record(Status.SUBMITTED, now+4); return t
    return build
for slots in (False, True):
    build = make(slots); build(0)
    gc.collect(); tracemalloc.start()
    live = [build(i) for i in range(100_000)]
    cur, _ = tracemalloc.get_traced_memory(); tracemalloc.stop()
    print(f"PY model slots={slots}: {(cur - 8*100_000 - sys.getsizeof([]))/100_000:.0f} B/wire (tracemalloc, minus list slot); getsizeof(transfer)={sys.getsizeof(live[0])}")
    del live
print("int 2_500_000:", sys.getsizeof(2_500_000), " ms timestamp int:", sys.getsizeof(time.time_ns()//1_000_000))
