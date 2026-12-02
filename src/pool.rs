pub const CORES_MULTIPLYING_FACTOR: usize = 2;
// static mut TASK_QUEUE: Vec<impl Future> = Vec::new();

#[allow(unused)]
pub fn tester() {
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
