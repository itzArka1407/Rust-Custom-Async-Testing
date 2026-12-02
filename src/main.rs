mod executor;
mod pool;
mod testing_future;
mod waker;

use executor::block_on;
use testing_future::TestingFuture;

fn main() {
    let a = TestingFuture(0);
    let result = block_on(a);
    println!("{result}");
}
