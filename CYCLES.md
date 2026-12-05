# Final Project: Cycles

**Author:** Davidetta Komeyan  
**Course:** CSCI 3334 – Systems Programming  
**Date:** December 4, 2026  

---

## Executive Summary

This project investigated, corrected, and optimized an existing concurrent Rust job-processing service.

The initial investigation identified three implementation defects and one scheduling inefficiency:

- Incorrect receiver mutex scope.
- Delayed budget reservation.
- Premature manager termination.
- Head-of-line blocking under First-Come, First-Served (FCFS) scheduling.

Each defect was addressed through incremental development cycles supported by testing, documentation, performance measurements, and Git commits.

The scheduling policy was improved by implementing First Fit, allowing eligible jobs to execute when older waiting jobs cannot fit within available capacity.

### Key Outcomes

| Performance Indicator | Result |
|---|---:|
| Original makespan | 203.48 seconds |
| Corrected FCFS makespan | 42.16 seconds |
| First Fit makespan | 41.76 seconds |
| Controlled Baseline makespan | 42.707 seconds |
| Controlled Solution makespan | 37.473 seconds |
| Controlled performance improvement | 12.26% |
| Original active tests passed | 11/17 |
| Final active tests passed | 25/25 |
| Independent regression tests added | 8 |
| Original test lines deleted | 0 |

The final implementation successfully processes the client workload while maintaining the specified worker and budget constraints.

All original client tests and the Baseline implementation were preserved. Changes were restricted to the authorized source files and the required project documentation.

---

## Project Objective

The objective of this project is to investigate, correct, and improve the performance of the existing Rust job-processing service while maintaining the client's functional requirements and resource constraints.

The development process follows an iterative engineering methodology:

1. Identify the problem.
2. Establish a hypothesis.
3. Conduct an experiment.
4. Implement a correction or improvement.
5. Verify the results.
6. Document findings and limitations.
7. Commit the completed changes.

---

## Client Requirements

### Functional Requirements

- Process all 1,000 jobs.
- Execute jobs concurrently.
- Dispatch every submitted job exactly once.
- Continue processing during quiet arrival periods.
- Terminate correctly after arrivals close and waiting jobs are dispatched.
- Release reserved resources upon job completion.

### Resource Constraints

| Resource | Client Specification |
|---|---:|
| Jobs per workload | 1,000 |
| Available workers | 8 |
| Available scheduling budget | 100 units |
| IO-class job cost | 10 units |
| CPU-class job cost | 35 units |
| Mean job duration | 200 ms |
| Mean arrival interval | 20 ms |

Both job classes perform CPU-bound work. The assigned costs represent scheduling constraints rather than measured hardware CPU utilization.

### Development Requirements

- Improve overall job completion time.
- Preserve existing client tests and the Baseline implementation.
- Add independent regression tests.
- Preserve the original workload and resource constraints.
- Modify only `src/solution.rs` and `src/tests.rs`.
- Create the required top-level `CYCLES.md` document.
- Commit changes incrementally throughout development.

---

# Cycle 1: Initial Investigation

## Observation

The original `README.md` claims that the job manager works correctly. However, the reported concerns involve:

- Inefficient worker concurrency.
- Budget violations.
- Premature termination.
- Inefficient scheduling.

The original implementation was examined against the requirements established in `CLIENT.md`.

## Hypothesis

The existing implementation does not fully satisfy the client's functional requirements, despite successfully compiling and completing some workloads.

## Experiment

The original test suite was executed without modifying the source code.

```powershell
cargo test --all-targets
```

## Results

| Metric | Result |
|---|---:|
| Total registered tests | 18 |
| Passed | 11 |
| Failed | 6 |
| Ignored | 1 |
| Test execution time | 2.02 seconds |
| Compilation | Successful |

### Failed Tests

- `engine::tests::bad_policy`
- `engine::tests::budget_wait`
- `engine::tests::gap`
- `engine::tests::wake`
- `tests::cpu_budget_limits_expensive_tasks`
- `tests::workers_accept_tasks_when_arrivals_are_slower_than_processing`

## Findings

### 1. Incorrect Budget Reservation

The manager dispatched two jobs costing 60 units each, exceeding the available budget of 100 units.

The combined resource requirement was:

```text
60 + 60 = 120 units
```

However, the budget was reported as zero during dispatch, indicating incorrect resource accounting.

### 2. Premature Termination

Tests involving gaps between arrivals failed, suggesting that the manager terminated before the producer finished submitting jobs.

### 3. Worker Concurrency

Source code inspection revealed that workers held the receiver mutex while executing jobs, preventing other workers from receiving jobs concurrently.

### 4. Scheduling Inefficiency

The First-Come, First-Served policy prevented eligible jobs from executing when the oldest waiting job could not fit within available capacity.

## Full Workload Experiment

The original implementation was executed using the client's unchanged workload of 1,000 jobs, eight workers, and 100 budget units.

```powershell
cargo run --release
```

### Performance Results

| Metric | Original Result |
|---|---:|
| Jobs completed | 1,000 |
| Makespan | 203.48 seconds |
| Average wait | 92,296.40 ms |
| Average turnaround | 92,495.45 ms |
| Peak reserved workers | 8/8 |
| Peak reported reserved budget | 35/100 |
| Final reserved workers | 0 |
| Final reserved budget | 0 |
| Throughput (jobs/makespan) | 4.91 jobs/sec |
| Task records | 1,000 |
| Monitor samples | 1,800 |

## Performance Analysis

Although all 1,000 jobs completed, the original implementation required 203.48 seconds.

The average job waiting time was approximately 92.3 seconds, despite an average recorded execution duration of approximately 199 milliseconds.

The peak reported budget of 35 units and the extended completion time are consistent with serialized worker execution.

Reserving eight worker slots does not demonstrate that eight workers are executing concurrently.

Additionally, the successful completion of this particular workload does not invalidate the six failed acceptance tests.

## Reflection

Successful compilation and workload completion do not establish correctness.

The original test results demonstrate that the implementation violates several client requirements.

The recorded workload results will serve as an initial performance reference for subsequent development cycles.

A controlled comparison against the client's Baseline policy will be performed after correcting the implementation.

---

# Cycle 2: Worker Concurrency

## Observation

The original implementation held the receiver mutex throughout job execution, preventing other workers from receiving jobs concurrently.

The original worker loop used the following statement:

```rust
while let Ok(x) = rx.lock().unwrap().recv() {
```

The mutex guard remained active throughout the loop body, including job execution.

## Hypothesis

Releasing the receiver mutex before executing a job will allow multiple workers to process jobs concurrently.

## Implementation

Modified `run_worker()` in `src/solution.rs`.

The following changes were implemented:

- Replaced the original while-let loop with an explicit loop.
- Restricted the mutex guard to the receive operation.
- Released the receiver mutex before executing the assigned job.
- Improved source code comments for maintainability.
- Preserved the remaining functional logic.

### Corrected Mutex Scope

```rust
let result = {
    let receiver = rx.lock().unwrap();
    receiver.recv()
};
```

The mutex guard is released when execution leaves the scoped block.

The assigned job can then execute without preventing other workers from receiving jobs.

## Experiment

```powershell
cargo test --all-targets
```

## Results

| Metric | Cycle 1 | Cycle 2 |
|---|---:|---:|
| Passed | 11 | 12 |
| Failed | 6 | 5 |
| Ignored | 1 | 1 |
| Execution time | 2.02 s | 2.03 s |

## Analysis

The revised implementation removes the receiver lock from the job execution phase, allowing concurrent processing.

The test suite reports one additional passing test. However, five tests continue to fail.

The unresolved budget accounting defect may become more apparent when multiple jobs execute concurrently.

## Reflection

Correcting the receiver mutex scope addresses the structural concurrency defect.

However, an additional regression test measuring overlapping execution intervals is necessary to verify actual concurrent execution.

The remaining budget accounting and termination defects must be corrected before reliable full-workload performance comparisons can be conducted.

---

# Cycle 3: Budget Accounting

## Observation

The original implementation reserved budget when a worker started executing a job rather than when the manager dispatched it.

This allowed multiple jobs to be dispatched without accounting for their combined resource requirements.

Consequently, the client's budget limit of 100 units could be exceeded.

## Hypothesis

Reserving both worker capacity and budget immediately upon dispatch will prevent the manager from assigning jobs that exceed available resources.

## Implementation

Modified three functions in `src/solution.rs`:

### `on_dispatch()`

- Reserve one worker slot.
- Reserve the assigned job's budget cost.
- Increment the dispatched-job counter.
- Update peak worker and budget reservations.

### `on_start()`

- Increment the started-job counter.
- Avoid duplicating worker or budget reservations.

### `free_cap()`

- Calculate available worker slots.
- Calculate remaining budget using actual reservations.
- Remove the previous budget-clamping expression that concealed excessive reservations.

### Corrected Resource Lifecycle

| Processing Stage | Responsibility |
|---|---|
| Dispatch | Reserve worker slot and budget |
| Start | Record job execution |
| Completion | Release worker slot and budget |

Peak budget tracking was moved to `on_dispatch()` to accurately represent reserved scheduling resources.

## Experiment

```powershell
cargo test --all-targets
```

## Results

| Metric | Cycle 1 | Cycle 2 | Cycle 3 |
|---|---:|---:|---:|
| Passed | 11 | 12 | 14 |
| Failed | 6 | 5 | 3 |
| Ignored | 1 | 1 | 1 |
| Execution time | 2.02 s | 2.03 s | 0.58 s |

### Previously Failing Tests Now Passing

- `engine::tests::bad_policy`
- `engine::tests::budget_wait`
- `engine::tests::wake`
- `tests::cpu_budget_limits_expensive_tasks`

### Remaining Failures

- `engine::tests::gap`
- `tests::producer_follows_a_scheduled_arrival_time`
- `tests::workers_accept_tasks_when_arrivals_are_slower_than_processing`

## Analysis

The test results support the hypothesis that reserving resources at dispatch improves budget enforcement.

Separating dispatch, execution, and completion responsibilities improves resource accounting and maintainability.

Three tests continue to fail, indicating that additional corrections are necessary.

## Reflection

The budget reservation correction improves compliance with the client's resource constraints.

However, the remaining failures indicate that the termination logic still requires correction.

The reduction in test execution time is recorded but does not independently establish an improvement in full-workload performance.

---

# Cycle 4: Premature Termination

## Observation

The original manager terminated when the waiting queue was empty and all currently arrived jobs had completed, even when the producer had additional jobs to submit.

This behavior violated the client's requirement to continue operating during quiet arrival periods.

## Hypothesis

Restricting manager termination to an empty waiting queue and closed arrivals will prevent premature shutdown and allow all submitted jobs to be processed.

## Implementation

Modified `should_stop()` in `src/solution.rs`.

The following changes were implemented:

- Removed the comparison between completed and arrived jobs.
- Required both an empty waiting queue and closed arrivals.
- Renamed Boolean parameters for readability.
- Updated source code comments to explain the termination requirements.

### Corrected Termination Condition

```rust
queue_empty && arrivals_closed
```

### Termination Decision Table

| Queue Empty | Arrivals Closed | Stop Manager |
|---|---|---|
| False | False | No |
| False | True | No |
| True | False | No |
| True | True | Yes |

The manager stops dispatching only when no additional jobs can arrive and no waiting jobs remain.

Already dispatched jobs must still be allowed to finish.

## Experiment

```powershell
cargo test --all-targets
```

## Results

| Metric | Cycle 1 | Cycle 2 | Cycle 3 | Cycle 4 |
|---|---:|---:|---:|---:|
| Passed | 11 | 12 | 14 | 17 |
| Failed | 6 | 5 | 3 | 0 |
| Ignored | 1 | 1 | 1 | 1 |
| Execution time | 2.02 s | 2.03 s | 0.58 s | 0.45 s |

### Previously Failing Tests Now Passing

- `engine::tests::gap`
- `tests::producer_follows_a_scheduled_arrival_time`
- `tests::workers_accept_tasks_when_arrivals_are_slower_than_processing`

## Analysis

The corrected termination condition allows the manager to remain operational during temporary arrival gaps.

All 17 active tests now pass without modifying the original client tests or the Baseline implementation.

The three reported implementation defects have been addressed:

1. Worker concurrency.
2. Incorrect budget reservation.
3. Premature manager termination.

## Reflection

The existing active test suite now passes successfully.

However, passing existing tests does not establish optimal scheduling performance or complete test coverage.

The next stage will measure the corrected FCFS implementation before introducing scheduling improvements.

---

# Cycle 5: Scheduling Performance Investigation and Optimization

## Part A: Corrected FCFS Performance

### Objective

Establish the performance of the corrected FCFS implementation before introducing changes to the scheduling algorithm.

### Experiment

The full client workload was executed after correcting worker concurrency, budget accounting, and premature termination.

```powershell
cargo run --release
```

### Results

| Metric | Original FCFS | Corrected FCFS |
|---|---:|---:|
| Jobs completed | 1,000 | 1,000 |
| Makespan (seconds) | 203.48 | 42.16 |
| Average wait (ms) | 92,296.40 | 11,028.70 |
| Average turnaround (ms) | 92,495.45 | 11,232.76 |
| Peak reserved workers | 8/8 | 8/8 |
| Peak reported reserved budget | 35/100 | 100/100 |
| Final reserved workers | 0 | 0 |
| Final reserved budget | 0 | 0 |
| Throughput (jobs/makespan) | 4.91 | 23.72 |

### Observed Performance Improvements

| Performance Indicator | Improvement |
|---|---:|
| Completion time reduction | 79.28% |
| Average waiting time reduction | 88.05% |
| Average turnaround reduction | 87.86% |
| Processing speedup | 4.83 times |
| Total time saved | 161.32 seconds |

### Analysis

The results indicate that the original implementation's concurrency defects were a significant performance bottleneck.

Correcting the worker mutex scope allowed concurrent job execution, while accurate resource accounting improved enforcement of the scheduling constraints.

All 1,000 jobs completed successfully, and all reserved resources were released upon completion.

### Limitations

The original and corrected workload runs were generated independently using random job durations, arrival times, and job classifications.

Therefore, these results provide an observed performance comparison rather than a controlled scheduling experiment.

A comparison against Baseline using identical workloads is necessary to isolate the performance impact of the scheduling policy.

---

## Part B: Head-of-Line Blocking

### Observation

The corrected FCFS policy checks only the oldest waiting job.

When that job cannot fit within available resources, subsequent eligible jobs are prevented from executing.

This behavior creates head-of-line blocking.

### Example

Assume the manager has:

- Four available worker slots.
- Thirty available budget units.

| Queue Position | Job Type | Cost | Fits Available Budget |
|---|---|---:|---|
| 1 | CPU | 35 | No |
| 2 | IO | 10 | Yes |
| 3 | IO | 10 | Yes |
| 4 | IO | 10 | Yes |

Under strict FCFS scheduling, none of the waiting jobs would be dispatched because the first job does not fit.

However, the three IO-class jobs could execute within the available resources.

### Hypothesis

Selecting the oldest eligible job instead of strictly selecting the oldest waiting job may improve resource utilization and reduce overall completion time.

---

## Part C: First Fit Scheduling

### Implementation

Modified `pop()` in `src/solution.rs` to:

- Search the waiting queue in arrival order.
- Identify the first job that fits available capacity.
- Remove and return only the selected job.
- Preserve the relative order of remaining waiting jobs.
- Return `None` when no eligible job exists.

The existing `VecDeque` data structure was retained.

### Scheduling Implementation

```rust
fn pop(&mut self, free: Capacity, _now: Duration) -> Option<WaitingTask> {
    let position = self.q.iter().position(|job| free.fits(job));

    match position {
        Some(index) => self.q.remove(index),
        None => None,
    }
}
```

### Scheduling Policy Comparison

| Characteristic | FCFS | First Fit |
|---|---|---|
| Checks oldest waiting job | Yes | Yes |
| Searches subsequent jobs | No | Yes |
| Allows eligible jobs to bypass blocked jobs | No | Yes |
| Maintains strict dispatch order | Yes | No |
| Reduces head-of-line blocking | No | Yes |
| Potential extended waiting for expensive jobs | Lower | Possible |

### Algorithm Complexity

- Worst-case dispatch time complexity: O(n).
- Waiting queue space complexity: O(n).
- Additional search space: O(1).

The policy retains a simple implementation while allowing capacity-aware dispatch decisions.

### Correctness Experiment

```powershell
cargo test --all-targets
```

### Correctness Results

| Metric | Result |
|---|---:|
| Passed | 17 |
| Failed | 0 |
| Ignored | 1 |
| Execution time | 0.52 seconds |

### Performance Experiment

```powershell
cargo run --release
```

### Performance Results

| Metric | Corrected FCFS | First Fit |
|---|---:|---:|
| Jobs completed | 1,000 | 1,000 |
| Makespan (seconds) | 42.16 | 41.76 |
| Average wait (ms) | 11,028.70 | 11,405.39 |
| Average turnaround (ms) | 11,232.76 | 11,623.33 |
| Peak reserved workers | 8/8 | 8/8 |
| Peak reserved budget | 100/100 | 100/100 |
| Final reserved workers | 0 | 0 |
| Final reserved budget | 0 | 0 |
| Throughput (jobs/makespan) | 23.72 | 23.95 |

### Reflection

First Fit preserved all existing active test results and completed the full workload within the client's resource constraints.

The observed makespan decreased by:

- 0.95% compared with corrected FCFS.
- 79.48% compared with the original implementation.

However, average waiting and turnaround times increased.

Because the workloads were independently generated, these results do not conclusively establish the superiority of First Fit.

First Fit also introduces the possibility of longer waiting times for expensive jobs when lower-cost jobs repeatedly bypass them.

A controlled comparison against Baseline is required to determine whether the scheduling optimization provides a measurable performance advantage.

---

# Cycle 6: Controlled Performance Benchmark

## Objective

Determine whether the First Fit scheduling policy improves completion time compared with the client's Baseline policy using identical jobs and planned arrival times.

## Hypothesis

Allowing eligible jobs to bypass blocked jobs will reduce head-of-line blocking, improve resource utilization, and decrease overall job completion time.

## Experiment

Executed the controlled comparison provided by the client:

```powershell
cargo test --release compare_solution_with_baseline -- --ignored --nocapture
```

Both scheduling policies processed the same 1,000 jobs under the unchanged client resource constraints.

## Results

| Metric | Result |
|---|---:|
| Jobs per workload | 1,000 |
| Baseline makespan | 42.707 seconds |
| Solution makespan | 37.473 seconds |
| Time saved | 5.234 seconds |
| Completion time reduction | 12.26% |
| Processing speedup | 1.14 times |
| Benchmark test | Passed |
| Total experiment duration | 80.24 seconds |

## Performance Calculation

The percentage reduction in completion time was calculated using:

```text
Improvement = ((Baseline - Solution) / Baseline) × 100

Improvement = ((42.707 - 37.473) / 42.707) × 100

Improvement = 12.26%
```

## Performance Visualization

```text
Baseline   |██████████████████████████████| 42.707 s
First Fit  |██████████████████████████    | 37.473 s
```

## Analysis

The controlled benchmark demonstrates that First Fit completed the identical generated workload faster than Baseline.

Unlike the independently generated workloads in earlier cycles, this experiment provides a direct comparison between the two scheduling policies.

The results support the hypothesis that reducing head-of-line blocking improves scheduling performance.

The benchmark also verified job completion and compliance with the worker and budget limits.

## Limitations

- The benchmark represents one randomly generated workload.
- Additional controlled runs would strengthen the reliability of the performance conclusions.
- Actual thread scheduling and arrival times may vary between executions.
- First Fit may increase waiting times for expensive jobs when lower-cost jobs repeatedly bypass them.

## Reflection

The optimized solution demonstrates measurable performance improvement while preserving the existing client tests.

First Fit was retained because it achieved the desired performance improvement without introducing unnecessary scheduling complexity.

The next cycle introduces independent regression tests to verify concurrency, resource reservation, termination, and capacity-aware scheduling behavior.

---

# Cycle 7: Independent Regression Testing

## Objective

Expand test coverage to independently validate the concurrency, resource accounting, termination, and scheduling corrections implemented during earlier development cycles.

## Hypothesis

Targeted regression tests will provide stronger evidence of correctness and help prevent previously identified defects from being reintroduced during future maintenance.

## Implementation

Added eight independent regression tests to `src/tests.rs`.

All existing client tests and the Baseline implementation were retained.

### Regression Test Results

| Test | Purpose | Result |
|---|---|---|
| `regression_workers_execute_concurrently` | Verify overlapping execution | Passed |
| `regression_budget_reserved_at_dispatch` | Verify immediate reservations | Passed |
| `regression_start_does_not_double_count_budget` | Prevent duplicate reservations | Passed |
| `regression_manager_survives_arrival_gaps` | Verify termination conditions | Passed |
| `regression_first_fit_bypasses_blocked_job` | Verify capacity-aware scheduling | Passed |
| `regression_first_fit_preserves_eligible_order` | Verify eligible job priority | Passed |
| `regression_first_fit_respects_capacity` | Verify resource constraints | Passed |
| `regression_mixed_workload_completes_exactly_once` | Verify job integrity | Passed |

## Experiment 1: Independent Regression Tests

```powershell
cargo test regression_
```

### Results

| Metric | Result |
|---|---:|
| Passed | 8 |
| Failed | 0 |
| Ignored | 0 |
| Filtered out | 18 |
| Execution time | 0.18 seconds |

## Experiment 2: Complete Test Suite

```powershell
cargo test --all-targets
```

### Results

| Metric | Result |
|---|---:|
| Total registered tests | 26 |
| Passed | 25 |
| Failed | 0 |
| Ignored | 1 |
| Execution time | 0.87 seconds |

The ignored performance comparison test was separately executed successfully during Cycle 6.

## Test Coverage Summary

| Metric | Original | Final |
|---|---:|---:|
| Registered tests | 18 | 26 |
| Active tests | 17 | 25 |
| Passed | 11 | 25 |
| Failed | 6 | 0 |
| Active test success rate | 64.71% | 100% |
| Independent regression tests added | 0 | 8 |

## Analysis

### Worker Concurrency

The concurrency regression test confirms that jobs execute during overlapping time intervals on different workers, rather than relying solely on reserved slot counts.

### Resource Accounting

The resource accounting tests verify that worker slots and budget are reserved at dispatch without being counted again when execution begins.

### Termination

The termination regression test verifies the conditions required to prevent premature manager shutdown.

### Scheduling

The scheduling tests verify that eligible jobs can bypass blocked jobs without violating capacity constraints or losing waiting jobs.

### Job Integrity

The mixed workload test verifies that every submitted job in the test completes exactly once and that all reserved resources are released upon completion.

## Reflection

All independent regression tests passed, and the existing active client tests continue to pass.

The expanded test suite provides stronger evidence that the corrected implementation satisfies the client's functional requirements.

Although successful tests cannot guarantee the absence of every possible defect, the additional coverage directly addresses the problems identified during this investigation.

---

# Final Validation

## Complete Development Test History

| Development Cycle | Passed | Failed | Ignored | Test Time |
|---|---:|---:|---:|---:|
| Cycle 1: Original implementation | 11 | 6 | 1 | 2.02 s |
| Cycle 2: Worker concurrency | 12 | 5 | 1 | 2.03 s |
| Cycle 3: Budget accounting | 14 | 3 | 1 | 0.58 s |
| Cycle 4: Premature termination | 17 | 0 | 1 | 0.45 s |
| Cycle 5: First Fit scheduling | 17 | 0 | 1 | 0.52 s |
| Cycle 7: Expanded test suite | 25 | 0 | 1 | 0.87 s |

Cycle 6 consisted of the separately executed controlled performance benchmark.

## Consolidated Performance Results

| Implementation | Makespan |
|---|---:|
| Original defective FCFS | 203.48 seconds |
| Corrected FCFS | 42.16 seconds |
| First Fit independent run | 41.76 seconds |
| Controlled Baseline | 42.707 seconds |
| Controlled First Fit | 37.473 seconds |

### Observed Full-Workload Performance

```text
Original FCFS   |████████████████████████████████████████| 203.48 s
Corrected FCFS  |████████                                |  42.16 s
First Fit       |████████                                |  41.76 s
```

### Controlled Scheduling Comparison

```text
Baseline        |██████████████████████████████| 42.707 s
First Fit       |██████████████████████████    | 37.473 s
```

The independent workload runs demonstrate an observed improvement after correcting the original implementation.

The controlled benchmark provides stronger evidence of the scheduling policy's performance because both policies processed identical generated jobs and planned arrival times.

---

# Repository Compliance

A final Git audit was conducted to verify compliance with the assignment's file modification restrictions.

## Authorized File Changes

| File | Modification |
|---|---|
| `src/solution.rs` | Corrected implementation and optimized scheduling |
| `src/tests.rs` | Added eight independent regression tests |
| `CYCLES.md` | Added development and performance documentation |

All other existing repository files remained unchanged.

## Verification Commands

### Modified Files

```powershell
git diff --name-status 6d5f4c0 HEAD
```

### Original Test Preservation

```powershell
git diff --numstat 6d5f4c0 HEAD -- src/tests.rs
```

### Development History

```powershell
git log --oneline
```

### Working Directory

```powershell
git status
```

### Rust Formatting

```powershell
cargo fmt -- --check
```

## Audit Results

| Compliance Check | Result |
|---|---|
| Authorized files only | Passed |
| Original test lines deleted | 0 |
| New test code added | 243 lines |
| Baseline implementation preserved | Passed |
| Original client tests preserved | Passed |
| Rust formatting validation | Passed |
| Incremental development commits | Passed |
| Working directory clean at audit | Passed |
| GitHub synchronization at audit | Passed |

---

# Development Commit History

The project was completed through incremental Git commits to preserve traceability and document the development process.

| Commit | Development Milestone |
|---|---|
| `20f34d8` | Cycle 1: Document original failures and performance |
| `b1356b5` | Cycle 2: Correct worker mutex scope and documentation |
| `d03beed` | Cycle 3: Correct budget reservation and resource accounting |
| `3995765` | Cycle 4: Prevent premature termination during arrival gaps |
| `f2fcf72` | Cycle 5: Implement and evaluate First Fit scheduling |
| `816347f` | Cycle 6: Validate scheduling improvement against Baseline |
| `8509b0e` | Cycle 7: Add eight independent regression tests |
| `23a2d56` | Finalize executive summary and technical conclusion |

---

# Final Conclusion

The project successfully addressed the reported concurrency, resource accounting, and termination defects while improving the scheduling efficiency of the job-processing service.

## Correctness

The final implementation demonstrated the following behavior during testing:

- Workers execute jobs concurrently.
- Resources are reserved immediately upon dispatch.
- Reserved worker slots remain within the limit of eight.
- Reserved budget remains within the limit of 100 units.
- Temporary arrival gaps do not terminate the manager.
- Submitted jobs complete exactly once.
- Reserved resources are released after completion.

## Performance

The original implementation completed 1,000 jobs in 203.48 seconds.

After implementation corrections and scheduling optimization, an independently generated workload completed in 41.76 seconds, representing an observed reduction of 79.48%.

The controlled benchmark provided stronger evidence of scheduling improvement by comparing Baseline and First Fit using identical jobs and planned arrival times.

| Controlled Performance Indicator | Result |
|---|---:|
| Baseline makespan | 42.707 seconds |
| First Fit makespan | 37.473 seconds |
| Time saved | 5.234 seconds |
| Completion time reduction | 12.26% |

## Final Testing

- All 25 active tests passed.
- Zero active tests failed.
- Eight independent regression tests were added.
- The ignored performance benchmark was executed separately and passed.
- Rust formatting validation passed.
- Original client tests and Baseline were preserved.

## Limitations and Future Improvements

The controlled benchmark represents one randomly generated workload.

Repeated experiments would provide stronger statistical evidence of scheduling performance.

First Fit may increase waiting times for expensive jobs when lower-cost jobs repeatedly bypass them.

Future investigations could evaluate:

- Aging-based scheduling to improve fairness.
- Alternative waiting queue structures.
- Resource-packing strategies.
- Additional controlled performance benchmarks.
- Waiting-time comparisons between job classes.
- Scheduling behavior under different arrival patterns.

These improvements should be evaluated without changing the client's fixed workload and resource constraints.

## Final Reflection

This project demonstrated that successful compilation and workload completion alone do not establish correctness.

Effective software engineering requires:

- Understanding client requirements.
- Investigating implementation behavior.
- Identifying the underlying causes of defects.
- Testing assumptions through reproducible experiments.
- Measuring performance instead of relying on unsupported claims.
- Documenting implementation changes.
- Maintaining readable and maintainable source code.
- Preserving existing functionality during optimization.

The incremental development process allowed each identified problem to be addressed, tested, and documented independently.

The final implementation satisfies the tested client requirements and demonstrates measurable scheduling improvement without modifying the protected client code.

---

**End of Report**