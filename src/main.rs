mod executor;
mod models;
mod pool;
mod testing_future;
mod waker;

use async_testing::TimerFuture;
use std::time::Duration;

use crate::models::new_spawner_and_executor;

fn main() {
    let (spawner, executor) = new_spawner_and_executor();

    spawner.spawn(async {
        println!("This is a working runtime that is gonna poll this");
        TimerFuture::new(Duration::from_secs(2)).await;
        println!("This is ending the task");
    });

    drop(spawner);
    executor.run();
}
