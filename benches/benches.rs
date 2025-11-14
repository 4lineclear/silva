use criterion::{
    BenchmarkGroup, BenchmarkId, Criterion, criterion_group, criterion_main,
    measurement::Measurement,
};
use silva::atom::AtomSpec;
use std::{hint::black_box, sync::Mutex, time::Duration};

fn criterion_benchmark(c: &mut Criterion) {
    let mut st = c.benchmark_group("st");
    simple::<silva::Local>("local", &mut st);
    simple::<silva::Shared>("shared", &mut st);
    drop(st);

    let mut mt = c.benchmark_group("mt");
    multi_threaded::<Mutex<silva::LocalArena<usize>>>("local", &mut mt);
    multi_threaded::<silva::SharedArena<usize>>("shared", &mut mt);

    drop(mt);
}

fn run_bench<T>(
    name: &str,
    g: &mut BenchmarkGroup<'_, impl Measurement>,
    mut run: impl FnMut(usize) -> T,
) {
    let g = g.measurement_time(Duration::from_secs(15));

    let work: &[usize] = &[10_000, 100_000, 1_000_000, 2_000_000];
    for work in work {
        let id = BenchmarkId::new(name, work);

        g.bench_with_input(id, work, |b, &work| {
            b.iter(|| run(work));
        });
    }
}

fn simple<AS: AtomSpec>(name: &str, g: &mut BenchmarkGroup<'_, impl Measurement>) {
    run_bench(name, g, |work| {
        let arena = silva::Arena::<usize, AS>::with_capacity(work);
        let mut prev = None;
        for i in black_box(0..work) {
            prev = Some(arena.push(prev, i).index());
        }
        arena
    });
}

fn multi_threaded<MT: MTArena<usize> + Sync>(
    name: &str,
    g: &mut BenchmarkGroup<'_, impl Measurement>,
) {
    use std::thread;

    let threads = thread::available_parallelism().unwrap().get() / 2;

    run_bench(name, g, |work| {
        let work = work / threads;
        let a = MT::new(work);
        let arena = &a;

        thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    let mut prev = None;
                    for i in black_box(0..work) {
                        prev = Some(arena.push(prev, i));
                    }
                    arena
                });
            }
        });

        a
    });
}

trait MTArena<T> {
    type AS: AtomSpec;

    fn new(cap: usize) -> Self;
    fn push(&self, parent: Option<silva::Index>, value: T) -> silva::Index;
}

impl MTArena<usize> for Mutex<silva::Arena<usize, silva::Local>> {
    type AS = silva::Local;

    fn new(cap: usize) -> Self {
        Mutex::new(silva::Arena::with_capacity(cap))
    }

    fn push(&self, parent: Option<silva::Index>, value: usize) -> silva::Index {
        self.lock().unwrap().push(parent, value).index()
    }
}

impl MTArena<usize> for silva::Arena<usize, silva::Shared> {
    type AS = silva::Shared;

    fn new(cap: usize) -> Self {
        silva::Arena::with_capacity(cap)
    }

    fn push(&self, parent: Option<silva::Index>, value: usize) -> silva::Index {
        self.push(parent, value).index()
    }
}

// Criterion::default().sample_size(10);
criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
