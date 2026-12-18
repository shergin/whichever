//! A method wider than its payloads': an enum whose `forward` takes the
//! operands, which it hands to the operation most variants hold, and two
//! tables, from which it answers the three source variants itself. The
//! hand writes one `match`; `whichever` writes it with
//! `call = forward(operands)`; before that option, `whichever` needed a
//! composition of two methods, two `match`es a call. One `forward` per
//! element over a 64 Ki-element collection in a random layout, at 8 and 32
//! variants.
//!
//! The group id is `wider`, function ids are the subject and the parameter
//! is the variant count, so `cargo bench --bench wider` runs the table.

use std::hint::black_box;

use criterion::measurement::WallTime;
use criterion::{
    criterion_group, criterion_main, BenchmarkGroup, BenchmarkId, Criterion, Throughput,
};
use dispatch_subjects::{build_nodes, slots, Node, Pattern};
use whichever_benchmarks::{for_each_wider_subject, sum_forward, LEN, SEED};

fn run<T: Node>(group: &mut BenchmarkGroup<'_, WallTime>) {
    let items: Vec<T> = build_nodes(LEN, Pattern::Shuffled, SEED);
    let parameters = slots(SEED ^ 2);
    let inputs = slots(SEED ^ 3);
    let operands = [SEED >> 40, SEED >> 48];
    group.bench_function(BenchmarkId::new(T::SUBJECT, T::VARIANTS), |b| {
        b.iter(|| {
            sum_forward(
                black_box(items.as_slice()),
                black_box(&operands),
                black_box(parameters.as_slice()),
                black_box(inputs.as_slice()),
            )
        })
    });
}

fn wider(c: &mut Criterion) {
    let mut group = c.benchmark_group("wider");
    group.throughput(Throughput::Elements(LEN as u64));
    for_each_wider_subject!(Any8, |T| run::<T>(&mut group));
    for_each_wider_subject!(Any32, |T| run::<T>(&mut group));
    group.finish();
}

criterion_group! {
    name = benches;
    config = whichever_benchmarks::criterion();
    targets = wider
}
criterion_main!(benches);
