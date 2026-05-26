use std::{
    pin::pin,
    task::{Context, Poll, RawWaker, RawWakerVTable, Waker},
    thread::Thread,
};

use triomphe::Arc;

struct TestingFuture(u32);

impl Future for TestingFuture {
    type Output = String;

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        self.0 += 1;
        match self.0 {
            10 => Poll::Ready(format!("Completed at {}", self.0)),
            _ => {
                let waker = cx.waker().clone();
                std::thread::spawn(move || {
                    //                    std::thread::sleep(std::time::Duration::from_millis(1000));
                    waker.wake();
                });
                Poll::Pending
            }
        }
    }
}

unsafe fn clone(ptr: *const ()) -> RawWaker {
    // increment Arc refcount
    let (arc, cloned) = unsafe {
        let new = Arc::from_raw(ptr as *const ThreadWaker);
        let cloned = new.clone();
        (new, cloned)
    };
    std::mem::forget(arc); // don't drop original
    RawWaker::new(Arc::into_raw(cloned) as *const (), &RAW_WAKER_VTABLE)
}

unsafe fn wake(ptr: *const ()) {
    // consumes the waker, so reconstruct Arc and let it drop
    let arc = unsafe { Arc::from_raw(ptr as *const ThreadWaker) };
    arc.0.unpark();
    // arc drops here, decrementing refcount
}

unsafe fn wake_by_ref(ptr: *const ()) {
    // doesn't consume, so forget after unpark
    let arc = unsafe { Arc::from_raw(ptr as *const ThreadWaker) };
    arc.0.unpark();
    std::mem::forget(arc);
}

unsafe fn drop_waker(ptr: *const ()) {
    // just reconstruct and drop to decrement refcount
    unsafe { drop(Arc::from_raw(ptr as *const ThreadWaker)) };
}

static RAW_WAKER_VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake_by_ref, drop_waker);
struct ThreadWaker(Thread);

fn block_on<F: Future<Output = String>>(fut: F) -> <F as Future>::Output {
    let mut pin = pin!(fut);
    // RC: 1 -- INIT of the raw thread waker -- tossed between threads to wake up the current
    // thread
    let thread_waker = Arc::new(ThreadWaker(std::thread::current()));
    let raw_waker = RawWaker::new(Arc::into_raw(thread_waker) as *const (), &RAW_WAKER_VTABLE);
    let waker = unsafe { Waker::from_raw(raw_waker) };
    let mut cx = Context::from_waker(&waker);

    loop {
        match pin.as_mut().poll(&mut cx) {
            Poll::Pending => std::thread::park(),
            Poll::Ready(v) => return v,
        }
    }
}

const CORES_MULTIPLYING_FACTOR: usize = 2;
// static mut TASK_QUEUE: Vec<impl Future> = Vec::new();

fn main() {
    let a = TestingFuture(0);
    let result = block_on(a);
    println!("{result}");
}

#[allow(unused)]
fn tester() {
    let mut a = 100;
    std::thread::scope(|s| {
        let cpu_cores_count = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1);

        let threads_spawn_amt = cpu_cores_count * CORES_MULTIPLYING_FACTOR; // Spawn these many
        // threads
        let mut thread_handles = Vec::with_capacity(threads_spawn_amt); // A ref to each thread
        // handle -- juggle tasks
        // in between

        for _ in 0..threads_spawn_amt {
            thread_handles.push(s.spawn(|| {}));
        }
    });
}
