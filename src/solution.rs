use std::collections::VecDeque;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use crate::client::policy::{Capacity, Policy, WaitingTask};
use crate::client::recording::{Counters, TaskRecord};
use crate::client::workload::{CPU_BUDGET, NUM_WORKERS, Task};
use crate::engine::Pool;

// Iteration 3
#[derive(Default)]
pub(crate) struct Solution {
    q: VecDeque<WaitingTask>,
}

impl Policy for Solution {
    fn push(&mut self, job: WaitingTask) {
        self.q.push_back(job);
    }

    fn pop(&mut self, free: Capacity, _now: Duration) -> Option<WaitingTask> {
        let mut best_index: Option<usize> = None;
        let mut best_duration = 0_u64;

        for (index, job) in self.q.iter().enumerate() {
            if free.fits(job) && (best_index.is_none() || job.task.duration_ms > best_duration) {
                best_index = Some(index);
                best_duration = job.task.duration_ms;
            }
        }

        self.q.remove(best_index?)
    }

    fn len(&self) -> usize {
        self.q.len()
    }
}

impl Solution {
    pub(crate) fn on_dispatch(c: &mut Counters, task: &Task) {
        c.workers_reserved += 1;
        c.cpu_reserved += task.cpu_cost;
        c.dispatched += 1;
        c.peak_workers = c.peak_workers.max(c.workers_reserved);
        c.peak_cpu = c.peak_cpu.max(c.cpu_reserved);
    }

    pub(crate) fn on_start(c: &mut Counters, _task: &Task) {
        c.started += 1;
    }

    pub(crate) fn free_cap(c: &Counters) -> Capacity {
        Capacity {
            slots: NUM_WORKERS - c.workers_reserved,
            budget: CPU_BUDGET - c.cpu_reserved,
        }
    }

    pub(crate) fn should_stop(_c: &Counters, queue_empty: bool, arrivals_closed: bool) -> bool {
        queue_empty && arrivals_closed
    }

    pub(crate) fn run_worker(
        worker_id: usize,
        rx: Arc<Mutex<mpsc::Receiver<WaitingTask>>>,
        pool: Arc<Pool>,
    ) -> Vec<TaskRecord> {
        let mut records = Vec::new();

        loop {
            let received = { rx.lock().unwrap().recv() };
            let Ok(waiting) = received else {
                break;
            };

            let task = waiting.task;
            let started = pool.start_task(worker_id, &task);
            task.run();
            let finished = pool.finish_task(worker_id, &task);

            records.push(TaskRecord {
                id: task.id,
                kind: task.kind,
                worker_id,
                cpu_cost: task.cpu_cost,
                requested_duration_ms: task.duration_ms,
                arrival: waiting.arrived_at,
                start: started - pool.origin(),
                finish: finished - pool.origin(),
            });
        }

        records
    }
}
