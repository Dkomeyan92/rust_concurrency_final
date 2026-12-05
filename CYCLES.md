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

## Cycle 3: Budget Accounting

### Observation

The original implementation reserved budget when a worker
started executing a job rather than when the manager
dispatched it.

This allowed multiple jobs to be dispatched without
accounting for their combined resource requirements,
potentially exceeding the client's budget of 100 units.

### Hypothesis

Reserving both worker capacity and budget at dispatch
will prevent the manager from assigning jobs that exceed
the available resources.

### Implementation

Modified three functions in src/solution.rs:

- on_dispatch(): Reserve worker capacity and budget
  immediately upon dispatch.
- on_start(): Record job execution without duplicating
  resource reservations.
- free_cap(): Calculate available resources using actual
  reservations without masking budget violations.

Peak budget tracking was moved to on_dispatch() to
accurately represent reserved resources.

### Experiment

cargo test --all-targets

### Results

| Metric | Cycle 1 | Cycle 2 | Cycle 3 |
|---|---:|---:|---:|
| Passed | 11 | 12 | 14 |
| Failed | 6 | 5 | 3 |
| Ignored | 1 | 1 | 1 |
| Execution time | 2.02 s | 2.03 s | 0.58 s |

The following previously failing tests now pass:

- engine::tests::bad_policy
- engine::tests::budget_wait
- engine::tests::wake
- tests::cpu_budget_limits_expensive_tasks

### Remaining Failures

- engine::tests::gap
- tests::producer_follows_a_scheduled_arrival_time
- tests::workers_accept_tasks_when_arrivals_are_slower_than_processing

### Reflection

The test results support the hypothesis that reserving
resources at dispatch improves budget enforcement.

The corrected resource lifecycle separates dispatch,
execution, and completion responsibilities, improving
correctness and maintainability.

Three tests continue to fail, indicating that additional
corrections are necessary.

The next cycle will address premature termination during
quiet arrival periods.

The reduction in test execution time is recorded but
does not establish an improvement in full-workload
performance.

## Cycle 4: Premature Termination

### Observation

The original manager terminated when the waiting queue
was empty and all currently arrived jobs had completed,
even when the producer had additional jobs to submit.

This behavior violated the client's requirement to
continue operating during quiet arrival periods.

### Hypothesis

Restricting termination to an empty waiting queue and
closed arrivals will prevent premature shutdown and
allow all submitted jobs to be processed.

### Implementation

Modified should_stop() in src/solution.rs.

- Removed the comparison between completed and arrived jobs.
- Required both an empty waiting queue and closed arrivals.
- Renamed Boolean parameters for readability.
- Updated comments to explain the termination requirements.

The revised termination condition is:

queue_empty && arrivals_closed

### Experiment

cargo test --all-targets

### Results

| Metric | Cycle 1 | Cycle 2 | Cycle 3 | Cycle 4 |
|---|---:|---:|---:|---:|
| Passed | 11 | 12 | 14 | 17 |
| Failed | 6 | 5 | 3 | 0 |
| Ignored | 1 | 1 | 1 | 1 |
| Execution time | 2.02 s | 2.03 s | 0.58 s | 0.45 s |

The following previously failing tests now pass:

- engine::tests::gap
- tests::producer_follows_a_scheduled_arrival_time
- tests::workers_accept_tasks_when_arrivals_are_slower_than_processing

### Reflection

The corrected termination condition allows the manager
to remain operational during temporary arrival gaps.

All 17 active tests now pass without modifying the
original client tests or Baseline implementation.

The three reported implementation defects have been
addressed:

1. Worker concurrency.
2. Incorrect budget reservation.
3. Premature manager termination.

However, passing the existing tests does not establish
optimal scheduling performance or complete test coverage.

The next stage will measure the corrected FCFS
implementation before introducing scheduling improvements.

Additional regression tests and performance comparisons
will be conducted to validate the final implementation.


## Cycle 5: Scheduling Performance Investigation

### Objective

Establish the performance of the corrected FCFS implementation
before introducing changes to the scheduling algorithm.

### Experiment

Executed the full client workload after correcting worker
concurrency, budget accounting, and premature termination.

Command:

cargo run --release

### Results

| Metric | Original FCFS | Corrected FCFS |
|---|---:|---:|
| Jobs completed | 1000 | 1000 |
| Makespan (seconds) | 203.48 | 42.16 |
| Average wait (ms) | 92296.40 | 11028.70 |
| Average turnaround (ms) | 92495.45 | 11232.76 |
| Peak reserved workers | 8/8 | 8/8 |
| Peak reserved budget | 35/100 | 100/100 |
| Final reserved workers | 0 | 0 |
| Final reserved budget | 0 | 0 |
| Throughput (jobs/makespan) | 4.91 | 23.72 |

### Performance Improvements

- Completion time reduction: 79.28%.
- Average waiting time reduction: 88.05%.
- Average turnaround reduction: 87.86%.
- Processing speedup: 4.83 times.
- Total execution time saved: 161.32 seconds.

### Analysis

The results indicate that the original implementation's
concurrency defects were a significant performance bottleneck.

Correcting the worker mutex scope allowed concurrent job
execution, while accurate resource accounting improved
enforcement of the scheduling constraints.

All 1,000 jobs completed successfully, and all reserved
resources were released upon completion.

### Limitations

The original and corrected workload runs were generated
independently using random job durations, arrival times,
and job classifications.

Therefore, these results provide an observed performance
comparison rather than a controlled scheduling experiment.

A comparison against Baseline using identical workloads
will be conducted after scheduling optimization.

### Next Investigation

The current FCFS policy still exhibits head-of-line blocking.

An alternative scheduling policy will be investigated to
determine whether selecting other eligible waiting jobs
can improve resource utilization and reduce makespan.

### Scheduling Optimization: First Fit

#### Observation

The corrected FCFS policy checks only the oldest waiting
job. When that job cannot fit within available resources,
subsequent eligible jobs are prevented from executing.

This behavior creates head-of-line blocking.

#### Hypothesis

Selecting the oldest eligible job instead of strictly
selecting the oldest waiting job may improve resource
utilization and reduce overall completion time.

#### Implementation

Modified pop() in src/solution.rs to:

- Search the waiting queue in arrival order.
- Identify the first job that fits available capacity.
- Remove and return only the selected job.
- Preserve the order of remaining waiting jobs.
- Return None when no eligible job exists.

The existing VecDeque data structure was retained.

#### Correctness Testing

Command:

cargo test --all-targets

Results:

- Passed: 17
- Failed: 0
- Ignored: 1
- Test execution time: 0.52 seconds

#### Performance Experiment

Command:

cargo run --release

| Metric | Corrected FCFS | First Fit |
|---|---:|---:|
| Jobs completed | 1000 | 1000 |
| Makespan (seconds) | 42.16 | 41.76 |
| Average wait (ms) | 11028.70 | 11405.39 |
| Average turnaround (ms) | 11232.76 | 11623.33 |
| Peak reserved workers | 8/8 | 8/8 |
| Peak reserved budget | 100/100 | 100/100 |
| Final reserved workers | 0 | 0 |
| Final reserved budget | 0 | 0 |
| Throughput (jobs/makespan) | 23.72 | 23.95 |

#### Reflection

First Fit preserved all existing active test results
and completed the full workload within the client's
resource constraints.

The observed makespan decreased by 0.95% compared
with corrected FCFS and 79.48% compared with the
original implementation.

However, average waiting and turnaround times increased.

Because the workloads were independently generated,
these results do not conclusively establish the
superiority of First Fit.

First Fit also introduces the possibility of longer
waiting times for expensive jobs when lower-cost jobs
repeatedly bypass them.

A controlled comparison against Baseline is required
to determine whether the scheduling optimization
provides a measurable performance advantage.

## Cycle 6: Controlled Performance Benchmark

### Objective

Determine whether the First Fit scheduling policy improves
completion time compared with the client's Baseline policy
using identical jobs and planned arrival times.

### Hypothesis

Allowing eligible jobs to bypass blocked jobs will reduce
head-of-line blocking, improve resource utilization,
and decrease overall job completion time.

### Experiment

Executed the comparison provided by the client:

cargo test --release compare_solution_with_baseline -- --ignored --nocapture

Both scheduling policies processed the same 1,000 jobs
under the unchanged client resource constraints.

### Results

| Metric | Result |
|---|---:|
| Jobs per workload | 1000 |
| Baseline makespan | 42.707 seconds |
| Solution makespan | 37.473 seconds |
| Time saved | 5.234 seconds |
| Completion time reduction | 12.26% |
| Processing speedup | 1.14 times |
| Benchmark test | Passed |
| Total experiment duration | 80.24 seconds |

### Calculation

Performance improvement:

((42.707 - 37.473) / 42.707) * 100 = 12.26%

### Analysis

The controlled benchmark demonstrates that First Fit
completed the identical workload faster than Baseline.

Unlike the independently generated workloads in earlier
cycles, this experiment provides a direct comparison
between the two scheduling policies.

The results support the hypothesis that reducing
head-of-line blocking improves scheduling performance.

### Limitations

The benchmark represents one randomly generated workload.
Additional controlled runs would strengthen the reliability
of the performance conclusions.

First Fit may also increase waiting times for expensive
jobs when lower-cost jobs repeatedly bypass them.

### Reflection

The optimized solution demonstrates measurable performance
improvement while preserving the existing client tests.

The next cycle will introduce independent regression tests
to verify concurrency, resource reservation, termination,
and capacity-aware scheduling behavior.

## Cycle 7: Independent Regression Testing

### Objective

Expand test coverage to independently validate the
concurrency, resource accounting, termination, and
scheduling corrections implemented during earlier cycles.

### Hypothesis

Targeted regression tests will provide stronger evidence
of correctness and help prevent previously identified
defects from being reintroduced during future maintenance.

### Implementation

Added eight independent regression tests to src/tests.rs.

All existing client tests and the Baseline implementation
were retained without intentional functional changes.

### Regression Test Results

| Test | Purpose | Result |
|---|---|---|
| regression_workers_execute_concurrently | Verify overlapping execution | Passed |
| regression_budget_reserved_at_dispatch | Verify immediate reservations | Passed |
| regression_start_does_not_double_count_budget | Prevent duplicate reservations | Passed |
| regression_manager_survives_arrival_gaps | Verify termination conditions | Passed |
| regression_first_fit_bypasses_blocked_job | Verify capacity-aware scheduling | Passed |
| regression_first_fit_preserves_eligible_order | Verify eligible job priority | Passed |
| regression_first_fit_respects_capacity | Verify resource constraints | Passed |
| regression_mixed_workload_completes_exactly_once | Verify job integrity | Passed |

### Experiment 1: Independent Regression Tests

Command:

cargo test regression_

Results:

- Passed: 8
- Failed: 0
- Ignored: 0
- Filtered out: 18
- Execution time: 0.18 seconds

### Experiment 2: Complete Test Suite

Command:

cargo test --all-targets

Results:

- Total registered tests: 26
- Passed: 25
- Failed: 0
- Ignored: 1
- Execution time: 0.87 seconds

The ignored performance comparison test was separately
executed successfully during Cycle 6.

### Test Coverage Summary

| Metric | Original | Final |
|---|---:|---:|
| Registered tests | 18 | 26 |
| Active tests | 17 | 25 |
| Passed | 11 | 25 |
| Failed | 6 | 0 |
| Active test success rate | 64.71% | 100% |
| Independent regression tests added | 0 | 8 |

### Analysis

The concurrency regression test confirms that jobs
execute during overlapping time intervals on different
workers, rather than relying solely on reserved slot counts.

The resource accounting tests verify that worker slots
and budget are reserved at dispatch without being counted
again when execution begins.

The termination test verifies that temporary arrival gaps
do not cause premature manager shutdown.

The scheduling tests verify that eligible jobs can bypass
blocked jobs without violating capacity constraints or
losing waiting jobs.

The mixed workload test confirms that every submitted
job completes exactly once and that all reserved
resources are released upon completion.

### Reflection

All independent regression tests passed, and the existing
active client tests continue to pass.

The expanded test suite provides stronger evidence that
the corrected implementation satisfies the client's
functional requirements.

Although successful tests cannot guarantee the absence
of every possible defect, the additional coverage directly
addresses the problems identified during this investigation.

## Executive Summary

This project investigated, corrected, and optimized
an existing concurrent Rust job-processing service.

The initial investigation identified three implementation
defects and one scheduling inefficiency:

- Incorrect receiver mutex scope.
- Delayed budget reservation.
- Premature manager termination.
- Head-of-line blocking under FCFS scheduling.

Each defect was addressed through incremental development
cycles supported by testing, documentation, and Git commits.

The scheduling policy was improved by implementing First Fit,
allowing eligible jobs to execute when older waiting jobs
cannot fit within available capacity.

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

The final implementation successfully processes the
client workload while maintaining the specified worker
and budget constraints.

All original client tests and the Baseline implementation
were preserved. Changes were restricted to the authorized
source files and the required CYCLES.md documentation.



## Final Conclusion

The project successfully addressed the reported concurrency,
resource accounting, and termination defects while improving
the scheduling efficiency of the job-processing service.

### Correctness

- Workers execute jobs concurrently.
- Resources are reserved immediately upon dispatch.
- Reserved worker slots do not exceed 8.
- Reserved budget does not exceed 100 units.
- Temporary arrival gaps do not terminate the manager.
- Every submitted job completes exactly once.
- Reserved resources are released after completion.

### Performance

The original implementation completed 1,000 jobs in
203.48 seconds.

After implementation corrections and scheduling optimization,
an independently generated workload completed in 41.76
seconds, representing an observed reduction of 79.48%.

The controlled benchmark provided stronger evidence of
scheduling improvement by comparing Baseline and First Fit
using identical jobs and planned arrival times.

Baseline completed the workload in 42.707 seconds, while
First Fit completed it in 37.473 seconds.

This represents a controlled improvement of 12.26%.

### Final Testing

- 25 active tests passed.
- Zero active tests failed.
- Eight independent regression tests were added.
- The ignored performance benchmark was executed separately
  and passed.
- Rust formatting validation passed.

### Repository Compliance

A final Git audit confirmed that only the following files
were added or modified:

- CYCLES.md
- src/solution.rs
- src/tests.rs

The test file contains 243 added lines and zero deleted
lines, confirming that the original tests were preserved.

### Limitations and Future Improvements

The controlled benchmark represents one randomly generated
workload. Repeated experiments would provide stronger
statistical evidence of scheduling performance.

First Fit may increase waiting times for expensive jobs
when lower-cost jobs repeatedly bypass them.

Future investigations could evaluate aging-based scheduling,
alternative queue structures, and resource-packing strategies
to improve fairness and performance.

### Final Reflection

This project demonstrated that successful compilation and
workload completion alone do not establish correctness.

Effective software engineering requires understanding client
requirements, investigating implementation behavior, testing
assumptions, measuring performance, and documenting changes.

The final implementation satisfies the tested client
requirements and demonstrates measurable scheduling
improvement without modifying the protected client code.