use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

static COUNTER: AtomicUsize = AtomicUsize::new(0);


fn count() {
    for _ in 0..100 {
        COUNTER.fetch_add(1, SeqCst);
    }
}

fn main() {

    std::thread::scope(|s| {
        for _ in 0..10 {
            s.spawn(|| {
                count();
            });
        }
    });

    println!("{}", COUNTER.load(SeqCst));
}
