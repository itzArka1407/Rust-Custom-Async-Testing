use std::{
    task::{RawWaker, RawWakerVTable, Waker},
    thread::Thread,
};

use triomphe::Arc;

struct ThreadWaker(Thread);

/// Builds a `Waker` that unparks the *current* thread when woken.
pub fn current_thread_waker() -> Waker {
    // RC: 1 -- INIT of the raw thread waker -- tossed between threads to wake up the current
    // thread
    let thread_waker = Arc::new(ThreadWaker(std::thread::current()));
    let raw_waker = RawWaker::new(Arc::into_raw(thread_waker) as *const (), &RAW_WAKER_VTABLE);
    unsafe { Waker::from_raw(raw_waker) }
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
