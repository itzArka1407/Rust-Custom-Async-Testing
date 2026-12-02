use std::task::Poll;

pub struct TestingFuture(pub u32, pub core::marker::PhantomPinned);

impl Future for TestingFuture {
    type Output = String;

    fn poll(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let this = unsafe { self.get_unchecked_mut() };
        this.0 += 1;
        match this.0 {
            10 => Poll::Ready(format!("Completed at {}", this.0)),
            _ => {
                let waker = cx.waker().clone();
                std::thread::spawn(move || {
                    // std::thread::sleep(std::time::Duration::from_millis(1000));
                    waker.wake();
                });
                Poll::Pending
            }
        }
    }
}
