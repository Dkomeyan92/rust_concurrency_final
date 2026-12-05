use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{NUM_WORKERS, Task};
use crate::engine::Pool;

// Store waiting jobs in arrival order for capacity-aware scheduling.
#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}

// Implement the client's dispatch policy interface.
impl Policy for Solution {
    // Add newly arrived jobs to the back of the queue.
    fn push(&mut self, j: WaitingTask) {
        self.q.push_back(j);
    }

    // Select the oldest eligible job that fits available worker and budget capacity.
    // Bypass blocked jobs to reduce idle resources and head-of-line blocking.
    fn pop(&mut self, free: Capacity, _now: Duration) -> Option<WaitingTask> {
        let position = self.q.iter().position(|job| free.fits(job));

        // Remove only the selected job, preserving the order of remaining jobs.
        match position {
            Some(index) => self.q.remove(index),
            None => None,
        }
    }

    // Return the number of jobs awaiting dispatch.
    fn len(&self) -> usize {
        self.q.len()
    }
}

// Manage resource reservations, worker execution, and termination.
impl Solution {
    // Reserve a worker slot and update dispatch statistics.
    // Reserve worker capacity and budget immediately upon dispatch.
    pub(crate) fn on_dispatch(c: &mut Counters, t: &Task) {
        c.workers_reserved += 1;
        c.cpu_reserved += t.cpu_cost;
        c.dispatched += 1;

        // Track peak resource reservations for performance analysis.
        if c.workers_reserved > c.peak_workers {
            c.peak_workers = c.workers_reserved;
        }

        if c.cpu_reserved > c.peak_cpu {
            c.peak_cpu = c.cpu_reserved;
        }
    }

    // Record the start of a job and its budget usage.
    // Record the start of a job without duplicating resource reservations.
    // Worker capacity and budget are already reserved during dispatch.
    pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
        c.started += 1;
    }

    // Calculate available worker slots and remaining scheduling budget.
    // Resources remain reserved from dispatch until job completion.
    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS - c.workers_reserved,
            budget: 100 - c.cpu_reserved,
        }
    }

    // Stop dispatching only after arrivals close and no jobs remain waiting.
    // Temporary gaps between arrivals must not terminate the manager.
    pub(crate) fn should_stop(_c: &Counters, queue_empty: bool, arrivals_closed: bool) -> bool {
        queue_empty && arrivals_closed
    }

    // Receive, execute, and record jobs assigned to a worker.
    pub(crate) fn run_worker(
        w: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        p: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut v = Vec::new();

        loop {
            // Release the receiver mutex before execution to allow concurrency.
            let result = {
                let receiver = rx.lock().unwrap();
                receiver.recv()
            };

            // Exit the worker when the job channel closes.
            let x = match result {
                Ok(job) => job,
                Err(_) => break,
            };

            // Record the start time of the assigned job.
            let t = x.task;
            let a = p.start_task(w, &t);

            // Execute the job without holding the receiver mutex.
            t.run();

            // Record completion and release reserved resources.
            let b = p.finish_task(w, &t);

            // Store job details and timing data for performance analysis.
            v.push(TaskRecord {
                id: t.id,
                kind: t.kind,
                worker_id: w,
                cpu_cost: t.cpu_cost,
                requested_duration_ms: t.duration_ms,
                arrival: x.arrived_at,
                start: a - p.origin(),
                finish: b - p.origin(),
            });
        }

        v
    }
}
