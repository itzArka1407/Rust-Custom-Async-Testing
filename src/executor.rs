use std::{
    pin::pin,
    task::{Context, Poll},
};

use crate::waker::current_thread_waker;

pub fn block_on<F: Future<Output = String>>(fut: F) -> <F as Future>::Output {
    let mut pin = pin!(fut);
    let waker = current_thread_waker();
    let mut cx = Context::from_waker(&waker);

    loop {
        match pin.as_mut().poll(&mut cx) {
            Poll::Pending => std::thread::park(),
            Poll::Ready(v) => return v,
        }
    }
}
