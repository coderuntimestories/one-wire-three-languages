import java.lang.reflect.*; import java.util.*;
public class Model {
  enum Currency { USD, EUR }
  enum Status { RECEIVED, LIMITS_CHECKED, SCREENED, FX_BOOKED, SUBMITTED, PENDING, SETTLED, REJECTED }
  record Party(String name, String account) {}
  record FxQuote(long quoteId, Currency target, long rateMicros, long expiresAtMillis) {}
  record StatusChange(Status status, long atMillis) {}
  static final class WireTransfer {
    final long id; final Party sender; final Party beneficiary; final long amountMinor; final Currency currency;
    Status status; FxQuote fxQuote; final List<StatusChange> history = new ArrayList<>();
    WireTransfer(long id, Party s, Party b, long a, Currency c){this.id=id;sender=s;beneficiary=b;amountMinor=a;currency=c;}
    void record(Status s, long now){ status=s; history.add(new StatusChange(s, now)); }
  }
  static WireTransfer build(long n){
    String line = "Alice Example|ACC-12345678901|Bob's Bolts GmbH|DE89370400440532013000";
    String[] f = line.split("\\|");
    WireTransfer t = new WireTransfer(n, new Party(f[0], f[1]), new Party(f[2], f[3]), 2_500_000L, Currency.USD);
    long now = System.currentTimeMillis();
    t.record(Status.RECEIVED, now); t.record(Status.LIMITS_CHECKED, now+1); t.record(Status.SCREENED, now+2);
    t.fxQuote = new FxQuote(n, Currency.EUR, 923_400, now+600_000); t.record(Status.FX_BOOKED, now+3);
    t.record(Status.SUBMITTED, now+4); return t;
  }
  static long[] deep(Object root, Map<String,long[]> by) throws Exception {
    IdentityHashMap<Object,Boolean> seen=new IdentityHashMap<>(); ArrayDeque<Object> q=new ArrayDeque<>(); q.add(root); long tot=0,n=0;
    while(!q.isEmpty()){ Object o=q.poll(); if(seen.containsKey(o)||o instanceof Enum||o instanceof Class) continue; seen.put(o,true);
      long s=SizeAgent.inst.getObjectSize(o); tot+=s; n++; by.computeIfAbsent(o.getClass().getSimpleName(),k->new long[2]); by.get(o.getClass().getSimpleName())[0]++; by.get(o.getClass().getSimpleName())[1]+=s;
      Class<?> c=o.getClass();
      if(c.isArray()){ if(!c.getComponentType().isPrimitive()) for(int i=0;i<Array.getLength(o);i++){Object v=Array.get(o,i); if(v!=null) q.add(v);} continue; }
      for(;c!=null;c=c.getSuperclass()) for(Field f:c.getDeclaredFields()){ if(Modifier.isStatic(f.getModifiers())||f.getType().isPrimitive()) continue; f.setAccessible(true); Object v=f.get(o); if(v!=null) q.add(v);} }
    return new long[]{tot,n};
  }
  public static void main(String[] a) throws Exception {
    Map<String,long[]> by=new TreeMap<>(); long[] r=deep(build(1),by);
    System.out.println("JAVA model: transfer shallow "+SizeAgent.inst.getObjectSize(build(2))+" B; graph "+r[0]+" B, "+r[1]+" objects");
    by.forEach((k,v)->System.out.printf("  %-14s x%d %d%n",k,v[0],v[1]));
    Runtime rt=Runtime.getRuntime(); for(int i=0;i<3;i++){System.gc();Thread.sleep(200);} long b=rt.totalMemory()-rt.freeMemory();
    List<WireTransfer> live=new ArrayList<>(100000); for(int i=0;i<100000;i++) live.add(build(i));
    for(int i=0;i<3;i++){System.gc();Thread.sleep(200);} long af=rt.totalMemory()-rt.freeMemory();
    System.out.printf("  heap delta 100k: %.1f B/wire%n",(af-b)/100000.0); System.out.println(live.size()>0?"":"");
  }
}
