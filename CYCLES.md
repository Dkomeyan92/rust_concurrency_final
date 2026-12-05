# Final Project: Cycles

## Project Objective

The objective is to investigate, correct, and improve the
performance of the existing Rust job-processing service
while maintaining the client's requirements.

## Client Requirements

- Process all 1,000 jobs.
- Maintain a maximum of 8 reserved worker slots.
- Maintain a maximum budget of 100 units.
- Execute jobs concurrently.
- Dispatch each submitted job exactly once.
- Continue processing during quiet arrival periods.
- Improve overall job completion time.
- Preserve existing client tests and Baseline.
- Modify only src/solution.rs and src/tests.rs.

## Cycle 1: Initial Investigation

### Observation

The original README claims that the job manager works
correctly. However, the reported concerns involve worker
concurrency, budget violations, premature termination,
and inefficient scheduling.

### Hypothesis

The implementation does not fully satisfy the requirements
specified in CLIENT.md.

### Experiment

Executed the original test suite without modifying
the source code.

Command:

cargo test --all-targets

### Results

| Metric | Result |
|---|---|
| Total tests | 18 |
| Passed | 11 |
| Failed | 6 |
| Ignored | 1 |
| Test execution time | 2.02 seconds |
| Compilation | Successful |

### Failed Tests

- engine::tests::bad_policy
- engine::tests::budget_wait
- engine::tests::gap
- engine::tests::wake
- tests::cpu_budget_limits_expensive_tasks
- tests::workers_accept_tasks_when_arrivals_are_slower_than_processing

### Findings

1. The manager dispatched two jobs costing 60 units each,
   exceeding the available budget of 100 units.

2. The budget was reported as zero during dispatch,
   indicating incorrect resource reservation.

3. Tests involving gaps between arrivals failed,
   suggesting premature manager termination.

4. Source code inspection revealed that workers hold
   the receiver mutex while executing jobs, potentially
   preventing parallel execution.

5. The first-come, first-served policy prevents eligible
   jobs from running when the first waiting job does not fit.

### Reflection

Successful compilation does not establish correctness.
The initial test results demonstrate that the original
implementation violates several client requirements.

Further experiments are needed to measure the original
completion time and verify each proposed correction.

### Full Workload Experiment

Command:

cargo run --release

The original implementation was executed using the client's
unchanged workload of 1,000 jobs, 8 workers, and 100 budget units.

| Metric | Original Result |
|---|---:|
| Jobs completed | 1000 |
| Makespan | 203.48 seconds |
| Average wait | 92296.40 ms |
| Average turnaround | 92495.45 ms |
| Peak reserved workers | 8/8 |
| Peak reserved budget | 35/100 |
| Final reserved workers | 0 |
| Final reserved budget | 0 |
| Throughput | 4.91 jobs/sec |
| Task records | 1000 |
| Monitor samples | 1800 |

### Performance Analysis

Although all 1,000 jobs completed, the original implementation
required 203.48 seconds. The average waiting time was
approximately 92.3 seconds.

The peak reported budget of 35 units and the extended completion
time are consistent with inefficient worker concurrency.

Reserving eight worker slots does not demonstrate that eight
workers are executing concurrently.

The successful workload completion does not invalidate the
six failed acceptance tests.

### Cycle 1 Conclusion

The original implementation is functionally unreliable and
demonstrates poor performance.

The recorded results will serve as the original implementation's
performance reference for subsequent development cycles.

A separate comparison against the client's Baseline policy
will be performed after correcting the implementation.


## Cycle 2: Worker Concurrency

### Observation

The original implementation held the receiver mutex
throughout job execution, preventing other workers
from receiving jobs concurrently.

### Hypothesis

Releasing the receiver mutex before executing a job
will allow multiple workers to process jobs concurrently.

### Implementation

Modified run_worker() in src/solution.rs.

- Replaced the while-let loop with an explicit loop.
- Restricted the mutex guard to the receive operation.
- Released the mutex before executing the assigned job.
- Improved source code comments for maintainability.
- Preserved the remaining functional logic.

### Experiment

cargo test --all-targets

### Results

| Metric | Cycle 1 | Cycle 2 |
|---|---:|---:|
| Passed | 11 | 12 |
| Failed | 6 | 5 |
| Ignored | 1 | 1 |
| Execution time | 2.02 s | 2.03 s |

### Reflection

The revised implementation removes the receiver lock
from the job execution phase, allowing concurrent
processing.

The test suite now reports one additional passing test.
However, five tests continue to fail.

The remaining budget accounting and termination defects
must be corrected before reliable performance comparisons
can be conducted.

Additional testing is required to verify concurrent
execution and measure its performance improvement.