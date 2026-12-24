use criterion::{Criterion, criterion_group, criterion_main};
use knotwork_core::{Break, Design, GridSource, Pivot};

fn bench(c: &mut Criterion) {
    let mut g = c.benchmark_group("weave");
    g.sample_size(10);
    let big = Design::grid(GridSource::new(1000, 1000));
    g.bench_function("plait 1000x1000 scaffold+weave", |b| b.iter(|| big.weave().unwrap()));
    let d = Design::grid(GridSource::new(20, 20));
    let k = d.weave().unwrap();
    g.bench_function("toggle_break 20x20", |b| {
        b.iter(|| d.toggle_break(&k, Pivot::new(10, 11), Break::Horizontal).unwrap())
    });
    g.finish();
}

criterion_group!(benches, bench);
criterion_main!(benches);
