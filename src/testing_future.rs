use std::task::Poll;

pub struct TestingFuture(pub u32);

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
                    // std::thread::sleep(std::time::Duration::from_millis(1000));
                    waker.wake();
                });
                Poll::Pending
            }
        }
    }
}
