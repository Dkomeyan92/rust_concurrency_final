# Final Project: Cycles

**Author:** Davidetta D. Komeyan  
**Course:** CSCI 3334 – Systems Programming  
**Semester:** Fall 2026  
**Submission Date:** December 5, 2026  

---

## Executive Summary

This project investigates, corrects, and optimizes an existing concurrent Rust job-processing service from the perspective of a senior engineer taking ownership of an unreliable implementation.

The initial investigation identified three implementation defects and one scheduling inefficiency:

- Incorrect receiver mutex scope.
- Delayed budget reservation.
- Premature manager termination.
- Head-of-line blocking under First-Come, First-Served (FCFS) scheduling.

Each issue was addressed through incremental development subcycles involving investigation, consultation, implementation, testing, and reflection.

First Fit scheduling was introduced to improve scheduling flexibility and reduce head-of-line blocking while preserving the client's resource constraints.

### Key Outcomes

| Performance Indicator | Result |
|---|---:|
| Original makespan | 203.48 seconds |
| Corrected FCFS makespan | 42.16 seconds |
| First Fit independent makespan | 41.76 seconds |
| Controlled Baseline makespan | 42.707 seconds |
| Controlled First Fit makespan | 37.473 seconds |
| Controlled performance improvement | 12.26% |
| Original active tests passed | 11/17 |
| Final active tests passed | 25/25 |
| Independent regression tests added | 8 |
| Original test lines deleted | 0 |

The final implementation completed the tested workloads within the specified worker and budget constraints.

The standalone workload runs used independently generated jobs. The controlled comparison used identical generated jobs and planned arrival times for both scheduling policies.

All original client tests and the Baseline implementation were preserved.

---

## Table of Contents

- [Step 0: Perplexity](#step-0-perplexity)
- [Step 1: Comprehension](#step-1-comprehension)
- [Step 2: Engagement](#step-2-engagement)
- [Step 3: Discourse](#step-3-discourse)
- [Step 4: Reflections](#step-4-reflections)
- [Appendix A: Final Validation](#appendix-a-final-validation)
- [Appendix B: Repository Compliance](#appendix-b-repository-compliance)
- [Appendix C: Development Commit History](#appendix-c-development-commit-history)

---

# Step 0: Perplexity

## 0.1 Initial Investigation

Upon reviewing the original README, I noticed several statements that appeared inconsistent with the behavior expected from a reliable concurrent job-processing service.

The original developer's claims of successful operation did not resolve the reported problems involving concurrency, resource accounting, termination, and scheduling performance.

Successful execution on one machine does not establish that a service satisfies its functional requirements under different workloads or execution conditions.

My initial objective was to determine whether the existing implementation actually satisfied the client's requirements before making changes.

## 0.2 Initial Questions

Before modifying the implementation, I identified the following questions:

1. Why does the service appear to execute jobs sequentially despite creating eight worker threads?

2. How can the manager dispatch jobs requiring more than 100 budget units?

3. Why does the manager terminate when additional jobs are scheduled to arrive?

4. Does First-Come, First-Served scheduling provide efficient resource utilization?

5. Does reserving eight worker slots mean that eight workers are actively executing?

6. Are the existing acceptance tests sufficient to establish correctness?

7. How can scheduling performance be compared fairly when workloads are randomly generated?

## 0.3 Initial Uncertainty

My initial concern was determining whether the reported problems originated from the scheduling policy, task manager, resource accounting, synchronization, or a combination of these components.

I also needed to distinguish between the original developer's interpretation of the system and the client's actual specification.

I treated the original README as a description of claims and reported symptoms rather than a reliable technical specification.

The client documentation, source code, acceptance tests, and measured execution results became the primary evidence for the investigation.

---

# Step 1: Comprehension

## 1.1 Project Objective

The objective is to investigate, correct, and improve the performance of an existing Rust job-processing service while maintaining the client's functional requirements and resource constraints.

The service processes jobs that arrive over time. Each job requires one worker slot and a specified amount of scheduling budget.

The manager selects waiting jobs that fit within the available resources and dispatches them to workers.

The scheduling policy determines which waiting job should execute next.

## 1.2 Client Requirements

The following requirements were established from CLIENT.md and the assignment instructions:

- Process all 1,000 jobs in the full workload.
- Maintain a maximum of eight reserved worker slots.
- Maintain a maximum scheduling budget of 100 units.
- Support concurrent worker execution.
- Dispatch each submitted job exactly once.
- Allow every dispatched job to finish.
- Reserve resources immediately upon dispatch.
- Release reserved resources upon completion.
- Continue processing during temporary arrival gaps.
- Stop dispatching only after arrivals close and the waiting queue becomes empty.
- Improve overall job completion time.
- Preserve the original client tests.
- Preserve the Baseline implementation.

## 1.3 Fixed Workload and Resource Constraints

| Resource | Client Specification |
|---|---:|
| Jobs per full workload | 1,000 |
| Available workers | 8 |
| Scheduling budget | 100 units |
| IO-class probability | Approximately 70% |
| CPU-class probability | Approximately 30% |
| IO-class job cost | 10 units |
| CPU-class job cost | 35 units |
| Mean job duration | 200 ms |
| Mean arrival interval | 20 ms |

Job durations and arrival intervals are randomly generated using exponential distributions.

Both IO-class and CPU-class jobs execute CPU-bound work.

The scheduling budget represents a resource-allocation constraint rather than actual hardware CPU utilization.

## 1.4 System Architecture

```text
Producer
   |
   | Submit arriving jobs
   v
Dispatch Policy
   |
   | Select eligible waiting job
   v
Task Manager
   |
   | Reserve worker slot and budget
   v
Shared Worker Channel
   |
   +--------+--------+--------+--------+
   |        |        |        |        |
 Worker 1 Worker 2 Worker 3  ...    Worker 8
   |        |        |                 |
   +--------+--------+-----------------+
                     |
                     v
             Record Completion
                     |
                     v
              Release Resources
```

The producer submits jobs to the manager.

The manager uses the dispatch policy to select an eligible job, reserves the necessary resources, and sends the job through the shared worker channel.

The assigned worker executes the job and releases the reserved resources upon completion.

The monitor records processing events, timing information, and resource reservations.

## 1.5 Understanding Resource Reservations

A job requires two resources:

- One worker slot.
- Its specified scheduling budget.

Both resources must be reserved when the manager dispatches the job.

The resources remain reserved while the job waits in the worker channel and while it executes.

| Processing Stage | Required Behavior |
|---|---|
| Arrival | Add job to the waiting queue |
| Dispatch | Reserve worker slot and budget |
| Start | Record execution without reserving resources again |
| Completion | Release worker slot and budget |
| Manager termination | Arrivals closed and waiting queue empty |

For example, three CPU-class jobs costing 35 units each require:

```text
35 + 35 + 35 = 105 units
```

Because the scheduling budget is limited to 100 units, all three jobs cannot be reserved simultaneously.

The third job must wait until sufficient resources become available.

## 1.6 Understanding Concurrency

Creating multiple worker threads does not guarantee concurrent execution.

If a worker holds a shared mutex throughout job execution, other workers may be prevented from receiving jobs.

The receiver mutex should protect the operation that receives a job rather than the entire execution of the job.

Reserved worker slots and actively executing workers are related but different measurements.

## 1.7 Understanding Termination

An empty waiting queue does not necessarily mean that the workload is complete.

Additional jobs may still be scheduled to arrive.

The manager must distinguish between:

- A temporarily empty waiting queue.
- A producer that has finished submitting every job.

The manager should stop dispatching only when arrivals are closed and the waiting queue is empty.

Already dispatched jobs must still be allowed to finish.

## 1.8 Understanding Scheduling

The original implementation uses First-Come, First-Served scheduling.

Under strict FCFS, the oldest waiting job must be dispatched before later waiting jobs.

This can produce head-of-line blocking.

For example:

| Queue Position | Job Type | Cost |
|---|---|---:|
| 1 | CPU | 35 |
| 2 | IO | 10 |
| 3 | IO | 10 |
| 4 | IO | 10 |

If 30 budget units are available, the first job cannot execute.

However, the three subsequent IO-class jobs could fit within the available budget if enough worker slots are available.

Strict FCFS prevents those eligible jobs from being dispatched.

The client permits alternative job-selection policies as long as the selected job fits within available capacity.

## 1.9 Performance Measurements

| Measurement | Meaning |
|---|---|
| Makespan | Time from the workload origin until the last job finishes |
| Wait time | Time between arrival and execution start |
| Execution time | Time between execution start and completion |
| Turnaround time | Wait time plus execution time |
| Throughput | Completed jobs divided by elapsed time |
| Peak reservations | Highest recorded worker and budget reservations |

Makespan is the primary optimization metric because the assignment requires reducing the time necessary to complete the workload.

## 1.10 Development Restrictions

The assignment established the following restrictions:

- Modify only src/solution.rs and src/tests.rs among existing files.
- Preserve the original client tests.
- Preserve the Baseline implementation.
- Add independent tests.
- Leave other existing repository files unchanged.
- Create CYCLES.md at the repository root.
- Commit changes incrementally.
- Submit a link to the forked repository.

---

# Step 2: Engagement

## Development Methodology

The investigation was conducted through seven development subcycles.

Each subcycle included an attempt to investigate or correct a specific issue, consultation to clarify technical questions, implementation where appropriate, and evaluation of the resulting behavior.

Consultation included reviewing CLIENT.md, examining the existing Rust implementation, studying acceptance-test output, and using AI assistance to clarify Rust behavior, develop proposed corrections, and design additional tests.

AI explanations and suggestions were not treated as proof of correctness.

Actual compilation, test execution, workload measurements, and Git verification were used to evaluate the proposed changes.

---

## Subcycle 1: Establishing Original Behavior

### Attempt

Before modifying the implementation, I executed the original test suite to determine whether the service satisfied the client's requirements.

```powershell
cargo test --all-targets
```

### Hypothesis

The existing implementation does not fully satisfy the requirements specified in CLIENT.md.

### Initial Test Results

| Metric | Result |
|---|---:|
| Total registered tests | 18 |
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

### Consultation

I reviewed the failed test output alongside the source code and client specification.

I also consulted AI to help distinguish the reported symptoms from their possible underlying causes.

The investigation indicated that the problems were not limited to the scheduling algorithm.

Resource accounting, synchronization, and manager termination also required correction.

### Important Findings

1. The manager dispatched jobs whose combined budget requirements exceeded the permitted limit.

2. Budget reservations were reported as zero during dispatch.

3. Tests involving temporary arrival gaps failed.

4. Source code inspection indicated that the receiver mutex was held while workers executed jobs.

5. The original scheduling policy prevented eligible jobs from executing when the oldest waiting job did not fit.

### Budget Reservation Example

The original manager dispatched two jobs costing 60 units each during a test.

```text
Job 1 cost: 60 units
Job 2 cost: 60 units

Combined requirement: 120 units
Available budget:     100 units
```

This provided evidence that the implementation could dispatch jobs requiring more resources than permitted.

### Implementation

No functional source-code changes were made during this subcycle.

Instead, I established the original implementation's behavior and documented a performance reference.

The original full workload was executed using:

```powershell
cargo run --release
```

### Original Workload Results

| Metric | Original Result |
|---|---:|
| Jobs completed | 1,000 |
| Makespan | 203.48 seconds |
| Average wait | 92,296.40 ms |
| Average turnaround | 92,495.45 ms |
| Peak reserved workers | 8/8 |
| Peak reported budget | 35/100 |
| Final reserved workers | 0 |
| Final reserved budget | 0 |
| Throughput | 4.91 jobs/sec |
| Task records | 1,000 |
| Monitor samples | 1,800 |

### Analysis

Although all 1,000 jobs completed, the original implementation required approximately three minutes and 23 seconds.

The average waiting time was approximately 92.3 seconds, despite an average recorded execution duration of approximately 199 milliseconds.

The extended execution time and low reported peak budget were consistent with serialized worker execution.

The recorded peak budget could not be treated as proof of correct resource accounting because budget reservation occurred at the wrong processing stage.

The successful workload completion did not invalidate the six failed acceptance tests.

### Learning Outcome

This investigation demonstrated that successful compilation and workload completion do not establish correctness.

The original results provided measurable evidence for evaluating subsequent implementation changes.

### Git Commit

`20f34d8` — Document original failures and performance.

---

## Subcycle 2: Correcting Worker Concurrency

### Attempt

I investigated worker synchronization first because the original runtime suggested that jobs might be executing sequentially.

The original implementation used:

```rust
while let Ok(x) = rx.lock().unwrap().recv() {
```

Although eight worker threads existed, the service appeared to execute only one job at a time.

### Hypothesis

Releasing the receiver mutex before executing a job will allow multiple workers to process jobs concurrently.

### Consultation

I consulted AI regarding the lifetime of a Rust mutex guard inside a while-let expression.

The explanation helped me recognize that the receiver mutex remained held throughout the loop body, including during job execution.

The problem was not the number of workers created.

The problem was the duration for which each worker held the shared receiver lock.

### Implementation

I modified run_worker() in src/solution.rs.

The receiver operation was placed inside a separate scope:

```rust
let result = {
    let receiver = rx.lock().unwrap();
    receiver.recv()
};
```

The mutex guard is dropped when execution leaves the scoped block.

The assigned job can then execute without preventing another worker from receiving a different job.

### Changes Implemented

- Replaced the original while-let loop with an explicit loop.
- Restricted the receiver mutex to the job-receive operation.
- Released the mutex before job execution.
- Improved source-code comments for maintainability.
- Preserved the remaining scheduling, budget, and termination logic.

### Implementation Difficulty

During implementation, the updated file initially failed to compile because the Boolean return type of should_stop() had inadvertently been omitted.

Rust reported error E0308, indicating a type mismatch.

The original function signature was restored by adding:

```rust
-> bool
```

This corrected the compilation problem without changing the existing termination logic.

### Verification

```powershell
cargo test --all-targets
```

### Results

| Metric | Original | After Concurrency Fix |
|---|---:|---:|
| Passed | 11 | 12 |
| Failed | 6 | 5 |
| Ignored | 1 | 1 |
| Execution time | 2.02 s | 2.03 s |

### Analysis

The corrected mutex scope allows workers to receive jobs while other workers execute assigned jobs.

However, the existing acceptance tests were not sufficient to establish that execution intervals actually overlapped.

The remaining budget and termination defects also prevented a reliable evaluation of full-workload performance at this stage.

### Learning Outcome

I learned that the scope and lifetime of a mutex guard can significantly affect the behavior of concurrent software.

A system may contain multiple worker threads without benefiting from concurrent execution if synchronization is implemented incorrectly.

### Git Commit

`b1356b5` — Correct worker mutex scope and improve code documentation.

---

## Subcycle 3: Correcting Budget Accounting

### Attempt

The original implementation reserved worker capacity during dispatch but delayed budget reservation until execution started.

This allowed the manager to dispatch additional jobs without accounting for resources already committed to jobs in the worker channel.

I investigated the relationship between:

- on_dispatch()
- on_start()
- free_cap()

### Hypothesis

Reserving resources immediately upon dispatch will prevent the manager from committing more budget than is available.

### Consultation

I reviewed the resource reservation guarantee in CLIENT.md and consulted AI to clarify the difference between dispatching a job and starting its execution.

The client requires worker capacity and budget to be reserved immediately upon dispatch.

A job waiting inside the worker channel must therefore already be included in the reserved resource totals.

### Implementation

I modified three functions in src/solution.rs.

#### on_dispatch()

The function now reserves the required worker slot and budget and records the dispatch event.

```rust
c.workers_reserved += 1;
c.cpu_reserved += t.cpu_cost;
c.dispatched += 1;
```

Peak resource reservation measurements are also updated during dispatch.

#### on_start()

The function records that a job has started without reserving the same budget again.

```rust
pub(crate) fn on_start(c: &mut Counters, _t: &Task) {
    c.started += 1;
}
```

#### free_cap()

The function calculates available capacity using the actual reserved resources.

The previous budget-clamping expression was removed because it could conceal excessive reservations rather than prevent them.

### Corrected Resource Lifecycle

| Event | Worker Reservation | Budget Reservation |
|---|---|---|
| Dispatch | Reserve | Reserve |
| Start | No additional reservation | No additional reservation |
| Completion | Release | Release |

### Verification

```powershell
cargo test --all-targets
```

### Results

| Metric | Subcycle 1 | Subcycle 2 | Subcycle 3 |
|---|---:|---:|---:|
| Passed | 11 | 12 | 14 |
| Failed | 6 | 5 | 3 |
| Ignored | 1 | 1 | 1 |
| Execution time | 2.02 s | 2.03 s | 0.58 s |

### Tests Passing After Resource Accounting Corrections

- engine::tests::bad_policy
- engine::tests::budget_wait
- engine::tests::wake
- tests::cpu_budget_limits_expensive_tasks

### Remaining Concerns

The remaining failures involved scheduled arrivals and temporary gaps between jobs.

### Analysis

The improved test results support the conclusion that reserving resources during dispatch corrects the budget accounting defect.

Changing test outcomes across development runs also reinforced the importance of considering execution timing when investigating concurrent systems.

### Learning Outcome

I learned that resources must be accounted for when they become committed rather than only when they become actively used.

This distinction is important in concurrent systems, resource allocation, and infrastructure capacity management.

### Git Commit

`d03beed` — Correct budget reservation and resource accounting.

---

## Subcycle 4: Correcting Premature Termination

### Attempt

After correcting budget accounting, three tests continued to fail.

The failures involved scheduled arrivals and temporary gaps between jobs.

I investigated the original should_stop() function and identified that the manager could terminate when all currently arrived jobs had completed, even though the producer had not submitted every scheduled job.

### Hypothesis

The manager must remain operational until the producer has finished submitting jobs and the waiting queue is empty.

### Consultation

I reviewed the producer and manager responsibilities described in CLIENT.md.

I also consulted AI to clarify why an empty waiting queue does not necessarily indicate that a concurrent workload is complete.

The termination condition must depend on whether additional jobs can arrive, rather than merely whether currently submitted jobs have completed.

### Implementation

I replaced the original termination condition with:

```rust
queue_empty && arrivals_closed
```

The revised condition terminates dispatching only when arrivals are closed and no waiting jobs remain.

Already dispatched jobs must still be allowed to finish.

### Termination Decision Table

| Queue Empty | Arrivals Closed | Stop Dispatching |
|---|---|---|
| False | False | No |
| False | True | No |
| True | False | No |
| True | True | Yes |

### Verification

```powershell
cargo test --all-targets
```

### Results

| Metric | Subcycle 1 | Subcycle 2 | Subcycle 3 | Subcycle 4 |
|---|---:|---:|---:|---:|
| Passed | 11 | 12 | 14 | 17 |
| Failed | 6 | 5 | 3 | 0 |
| Ignored | 1 | 1 | 1 | 1 |
| Execution time | 2.02 s | 2.03 s | 0.58 s | 0.45 s |

### Analysis

All 17 existing active tests passed following the termination correction.

This provided evidence that the three implementation defects had been addressed.

However, scheduling performance still required investigation.

### Learning Outcome

I learned that temporary inactivity and permanent completion are different system states.

A concurrent service must account for future work before deciding to terminate.

### Git Commit

`3995765` — Prevent premature termination during arrival gaps.

---

## Subcycle 5: Scheduling Investigation and Optimization

### Attempt 1: Measure Corrected FCFS Performance

Before changing the scheduling policy, I wanted to determine how much observed improvement resulted from correcting the implementation defects.

I executed the corrected implementation while retaining FCFS scheduling.

```powershell
cargo run --release
```

### Results

| Metric | Original FCFS | Corrected FCFS |
|---|---:|---:|
| Jobs completed | 1,000 | 1,000 |
| Makespan | 203.48 s | 42.16 s |
| Average wait | 92,296.40 ms | 11,028.70 ms |
| Average turnaround | 92,495.45 ms | 11,232.76 ms |
| Peak reserved workers | 8/8 | 8/8 |
| Peak reported budget | 35/100 | 100/100 |
| Final reserved workers | 0 | 0 |
| Final reserved budget | 0 | 0 |
| Throughput | 4.91 jobs/sec | 23.72 jobs/sec |

### Observed Improvements

| Performance Indicator | Improvement |
|---|---:|
| Completion time reduction | 79.28% |
| Average waiting time reduction | 88.05% |
| Average turnaround reduction | 87.86% |
| Processing speedup | 4.83 times |
| Time saved | 161.32 seconds |

### Analysis

The corrected FCFS implementation demonstrated a substantial observed improvement over the original implementation.

The results indicated that the concurrency and resource-management defects were important performance bottlenecks.

However, these workloads were generated independently.

The comparison therefore cannot establish the exact performance contribution of each individual correction.

### Attempt 2: Investigate Head-of-Line Blocking

Although corrected FCFS performed substantially better, its scheduling policy continued to prevent eligible jobs from running when the oldest waiting job did not fit.

Consider the following available resources:

- Four available worker slots.
- Thirty available budget units.

| Queue Position | Job Type | Cost | Fits |
|---|---|---:|---|
| 1 | CPU | 35 | No |
| 2 | IO | 10 | Yes |
| 3 | IO | 10 | Yes |
| 4 | IO | 10 | Yes |

Under strict FCFS, no job would be dispatched.

However, the three IO-class jobs could execute within the available capacity.

### Consultation

I reviewed the dispatch-policy requirements in CLIENT.md.

The specification permits the policy to return waiting jobs in any order, provided the selected job fits within available capacity.

I consulted AI regarding alternative scheduling approaches and considered whether the existing VecDeque could support a capacity-aware policy without introducing unnecessary complexity.

### Alternative Scheduling Strategies

#### First Fit

Search the waiting queue and select the first job that fits the available resources.

Advantages:

- Reduces head-of-line blocking.
- Preserves relative priority among eligible jobs.
- Requires minimal structural changes.
- Maintains a relatively simple implementation.

Limitation:

- Expensive jobs may experience prolonged waiting.

#### Separate Queues

Maintain separate waiting queues for IO-class and CPU-class jobs.

Advantages:

- Organizes jobs by resource requirements.
- May simplify certain resource-selection decisions.

Limitations:

- Requires an additional policy for selecting between queues.
- May introduce fairness concerns.
- Increases implementation complexity.

#### Shortest Job First

Prioritize eligible jobs according to their requested execution durations.

Advantages:

- May improve average waiting or turnaround time.
- Allows shorter jobs to complete earlier.

Limitations:

- Longer jobs may experience prolonged waiting.
- Requires duration-based scheduling decisions.
- Does not guarantee improved overall makespan.

### Scheduling Decision

I selected First Fit because it directly addresses head-of-line blocking while requiring minimal changes to the existing data structure.

Separate Queues and Shortest Job First were considered conceptual alternatives but were not implemented or benchmarked.

### Implementation

I modified pop() in src/solution.rs to search the waiting queue for the first eligible job.

```rust
let position = self.q.iter().position(|job| free.fits(job));

match position {
    Some(index) => self.q.remove(index),
    None => None,
}
```

### Scheduling Behavior

The revised policy:

- Examines jobs in arrival order.
- Finds the first job that fits available resources.
- Removes only the selected job.
- Preserves the relative order of remaining jobs.
- Returns None when no waiting job fits.

The original VecDeque data structure was retained.

### Algorithm Complexity

| Operation | Complexity |
|---|---|
| Worst-case dispatch search and removal | O(n) |
| Waiting queue storage | O(n) |
| Additional search space | O(1) |

### Scheduling Policy Comparison

| Characteristic | FCFS | First Fit |
|---|---|---|
| Checks oldest job | Yes | Yes |
| Examines subsequent jobs | No | Yes |
| Allows eligible jobs to bypass blocked jobs | No | Yes |
| Preserves strict dispatch order | Yes | No |
| Reduces head-of-line blocking | No | Yes |
| Potential prolonged waiting for expensive jobs | Lower | Possible |

### Correctness Verification

```powershell
cargo test --all-targets
```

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

### Results

| Metric | Corrected FCFS | First Fit |
|---|---:|---:|
| Jobs completed | 1,000 | 1,000 |
| Makespan | 42.16 s | 41.76 s |
| Average wait | 11,028.70 ms | 11,405.39 ms |
| Average turnaround | 11,232.76 ms | 11,623.33 ms |
| Peak reserved workers | 8/8 | 8/8 |
| Peak reserved budget | 100/100 | 100/100 |
| Final reserved workers | 0 | 0 |
| Final reserved budget | 0 | 0 |
| Throughput | 23.72 jobs/sec | 23.95 jobs/sec |

### Analysis

The observed makespan decreased by approximately 0.95% compared with the corrected FCFS run.

However, average waiting and turnaround times increased.

This prompted further investigation because reducing head-of-line blocking did not automatically improve every measured performance indicator.

The recorded average execution durations also differed.

| Implementation | Average Recorded Execution |
|---|---:|
| Original FCFS | 199.05 ms |
| Corrected FCFS | 204.06 ms |
| First Fit | 217.94 ms |

The workloads were independently generated, making a direct scheduling comparison unreliable.

### Learning Outcome

I learned that a scheduling optimization can improve one metric while producing less favorable results in another.

I also recognized the importance of comparing identical workloads before making conclusions about algorithm performance.

### Git Commit

`f2fcf72` — Implement and evaluate First Fit scheduling.

---

## Subcycle 6: Controlled Performance Benchmark

### Attempt

The independent workload experiments did not conclusively establish whether First Fit outperformed FCFS.

The next objective was to isolate scheduling performance by comparing both policies using identical generated jobs and planned arrival times.

### Hypothesis

First Fit can reduce overall completion time by dispatching eligible waiting jobs that would otherwise remain blocked under FCFS.

### Consultation

I reviewed the client's provided performance comparison in src/tests.rs.

The benchmark generates one workload and runs both Baseline and Solution against that workload.

I consulted AI regarding the interpretation of controlled performance comparisons and the distinction between measured improvement and general algorithm superiority.

### Implementation

No additional scheduling changes were made during this subcycle.

The provided comparison was executed without modifying the original benchmark.

```powershell
cargo test --release compare_solution_with_baseline -- --ignored --nocapture
```

### Results

| Metric | Result |
|---|---:|
| Jobs per workload | 1,000 |
| Baseline makespan | 42.707 seconds |
| First Fit makespan | 37.473 seconds |
| Time saved | 5.234 seconds |
| Completion time reduction | 12.26% |
| Processing speedup | 1.14 times |
| Benchmark test | Passed |
| Total experiment duration | 80.24 seconds |

### Performance Calculation

```text
Percentage Improvement =
((Baseline Time - Solution Time) / Baseline Time) * 100

= ((42.707 - 37.473) / 42.707) * 100

= (5.234 / 42.707) * 100

= 12.26%
```

### Controlled Performance Visualization

```text
Baseline   |##############################| 42.707 s
First Fit  |##########################    | 37.473 s
```

### Analysis

Both policies completed the same generated workload.

First Fit completed the workload 5.234 seconds faster than Baseline.

The benchmark also checked job completion and compliance with the worker and budget limits.

The results support the hypothesis that capacity-aware scheduling can improve completion time by reducing head-of-line blocking.

### Limitations

- The benchmark represents one randomly generated workload.
- Actual thread scheduling may differ between executions.
- Actual arrival timing may differ despite identical planned arrival times.
- First Fit may increase waiting times for expensive jobs.
- Additional controlled experiments would strengthen the performance conclusions.

### Implementation Decision

I retained First Fit because it demonstrated measurable improvement in the controlled benchmark while maintaining a relatively simple implementation.

The results do not establish that First Fit is optimal for every workload.

### Learning Outcome

I learned that performance measurements must be interpreted within the conditions of the experiment.

A controlled benchmark provides stronger evidence than comparing independently generated workloads.

### Git Commit

`816347f` — Validate scheduling improvement against client Baseline.

---

## Subcycle 7: Independent Regression Testing

### Attempt

All 17 existing active tests passed following the implementation corrections and scheduling optimization.

However, passing the provided acceptance tests did not establish that every corrected behavior had been independently verified.

For example, the number of reserved worker slots does not prove that jobs execute concurrently.

I wanted additional tests that directly addressed the identified defects.

### Consultation

I reviewed the existing src/tests.rs file to understand its helper functions, workload construction, reporting interfaces, and testing conventions.

I consulted AI for assistance designing targeted regression tests compatible with the existing client interfaces.

The proposed tests were evaluated against the client specification and the problems identified during earlier development subcycles.

### Implementation

I appended eight independent regression tests to src/tests.rs.

The original tests and Baseline implementation were preserved.

### Independent Regression Test Coverage

| Test Area | Purpose |
|---|---|
| Worker concurrency | Verify overlapping execution intervals |
| Dispatch reservations | Verify immediate worker and budget reservation |
| Start accounting | Prevent duplicate budget reservations |
| Manager termination | Verify correct stopping conditions |
| First Fit bypass | Verify that eligible jobs bypass blocked jobs |
| First Fit order | Verify priority among eligible jobs |
| Capacity constraints | Verify available worker and budget limits |
| Mixed workload integrity | Verify that jobs complete exactly once |

### Experiment 1: Independent Regression Tests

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

### Experiment 2: Complete Test Suite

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

The ignored performance comparison test had already been executed separately during Subcycle 6.

### Analysis of Regression Coverage

#### Worker Concurrency

The concurrency regression test creates multiple jobs and verifies overlapping execution intervals between different workers.

This provides stronger evidence of concurrent execution than reserved worker counts alone.

#### Resource Accounting

The resource accounting tests verify that worker capacity and budget are reserved at dispatch and are not reserved again when execution begins.

#### Termination

The termination regression test evaluates the combinations of queue state and arrival closure required to prevent premature shutdown.

#### Scheduling

The scheduling tests verify that eligible jobs can bypass blocked jobs without exceeding resource capacity or losing waiting jobs.

#### Job Integrity

The mixed workload test verifies that submitted jobs complete exactly once.

It also checks resource constraints and the release of reserved resources upon completion.

### Learning Outcome

I learned that regression tests should directly target the behavior that a correction is intended to establish.

General workload completion does not independently prove concurrency, correct resource reservation, or scheduling behavior.

### Git Commit

`8509b0e` — Add eight independent regression tests.

---

# Step 3: Discourse

## 3.1 Objective

The purpose of this discourse is to compare technical approaches with two classmates and examine how different debugging priorities, scheduling strategies, and testing methods influence the investigation.

The comparison focuses on common technical issues rather than treating each investigation as an unrelated summary.

## 3.2 Participants

- Davidetta Komeyan
- Jaime Carrizales
- Ariana Alcantar

## 3.3 My Technical Approach

I approached the assignment from a software engineering and systems administration perspective.

My initial priority was to establish the original implementation's behavior through acceptance testing and full-workload measurements.

The initial results showed:

- 11 passing tests.
- 6 failing tests.
- 1 ignored benchmark test.
- 203.48 seconds to complete 1,000 jobs.

I addressed worker synchronization first because the original execution behavior suggested serialized processing.

I then corrected budget reservation and premature manager termination.

Once all existing active tests passed, I implemented First Fit scheduling and performed a controlled comparison against Baseline.

My final implementation demonstrated a 12.26% reduction in completion time during the controlled benchmark.

I also introduced eight independent regression tests to verify the corrected behavior.

---

## 3.4 Jaime Carrizales: Technical Approach

Jaime began by executing the original acceptance tests.

His initial results were:

- 10 passing tests.
- 7 failing tests.
- 1 ignored benchmark test.

Unlike my investigation, Jaime prioritized budget reservation before worker synchronization.

After moving resource reservation to dispatch, his test results improved to 14 passing tests and three failing tests.

He subsequently corrected premature termination and worker synchronization.

An important aspect of Jaime's investigation was his exploration of multiple scheduling strategies.

### Scheduling Experiments

| Scheduling Strategy | Reported Result |
|---|---:|
| First Fit, first benchmark | 0.99% slower |
| First Fit, second benchmark | 2.74% slower |
| Longer-duration prioritization | 3.04% slower |
| Higher-cost prioritization | 4.71% slower |
| Backfilling | 7.82% improvement |

Jaime investigated backfilling after his earlier scheduling strategies did not produce the desired performance improvement.

His implementation estimates when running jobs will finish and determines whether another waiting job can execute without delaying an older blocked job.

### Final Reported Benchmark

| Metric | Result |
|---|---:|
| Jobs completed | 1,000 |
| Baseline makespan | 41.855 seconds |
| Solution makespan | 38.581 seconds |
| Time saved | 3.274 seconds |
| Performance improvement | 7.82% |

Jaime also added regression tests addressing concurrent execution, capacity-aware dispatch, and backfilling behavior.

His investigation demonstrated the importance of continuing to explore alternatives when an initially reasonable scheduling strategy does not produce the expected results.

---

## 3.5 Ariana Alcantar: Technical Approach

Ariana also began by investigating resource reservation.

Her initial acceptance-test results were:

- 10 passing tests.
- 7 failing tests.
- 1 ignored benchmark test.

She identified that worker slots were reserved during dispatch while budget reservation was delayed until execution began.

After correcting resource reservation, her results improved to 14 passing tests and three failing tests.

During implementation, Ariana encountered Rust error E0425 because the task parameter remained named _t while the modified code referenced t.cpu_cost.

She corrected the parameter name and successfully compiled the implementation.

Ariana subsequently addressed premature termination, capacity-aware scheduling, and worker synchronization.

Like my implementation, Ariana adopted First Fit scheduling.

### Independent Regression Tests

Ariana introduced two targeted regression tests:

- fit_aware_dispatch_skips_blocking_head_job
- workers_execute_tasks_concurrently

The first test verified that the scheduler could bypass a waiting job that exceeded available capacity.

The second test verified overlapping execution intervals between workers.

### Reported Test Results

| Metric | Result |
|---|---:|
| Active tests passed | 19 |
| Failed tests | 0 |
| Ignored benchmark tests | 1 |
| Independent regression tests | 2 |

A controlled performance result was not included in the material shared with me.

Ariana's investigation demonstrates the importance of targeted regression testing and resolving specific implementation difficulties.

---

## 3.6 Comparison of All Three Approaches

### Debugging Priorities

| Technical Area | My Approach | Jaime | Ariana |
|---|---|---|---|
| First correction | Worker synchronization | Budget reservation | Budget reservation |
| Second correction | Budget reservation | Termination | Termination |
| Worker synchronization | Addressed first | After termination | After scheduling |
| Scheduling policy | First Fit | Backfilling | First Fit |
| Independent tests added | 8 | 3 | 2 |
| Existing active tests | Passed | Passed | Passed |

Although we addressed the same implementation defects, our initial investigation priorities differed.

My approach emphasized the original system's poor performance and apparent serialized execution.

Jaime and Ariana prioritized the resource accounting defect identified in the failed tests.

The comparison demonstrates that different starting points can lead to similar functional corrections.

### Initial Test Results

| Participant | Passed | Failed | Ignored |
|---|---:|---:|---:|
| My investigation | 11 | 6 | 1 |
| Jaime | 10 | 7 | 1 |
| Ariana | 10 | 7 | 1 |

The differing original test results were particularly interesting.

Although we investigated the same original implementation, the number of passing and failing tests was not identical.

These differences may reflect execution timing and thread scheduling, although we did not conduct a controlled experiment to establish the exact cause.

This reinforced the importance of targeted regression tests rather than relying on a single execution of a concurrent test suite.

---

## 3.7 Scheduling Strategy Comparison

The most significant difference between our investigations was the scheduling policy.

Ariana and I implemented First Fit.

Jaime investigated several additional strategies and ultimately implemented backfilling.

### First Fit

First Fit selects the oldest waiting job that fits the currently available worker and budget capacity.

Advantages:

- Reduces head-of-line blocking.
- Preserves relative priority among eligible jobs.
- Requires relatively little additional scheduling state.
- Maintains a simple implementation.

Limitation:

- Expensive jobs may experience prolonged waiting when smaller jobs repeatedly bypass them.

### Backfilling

Backfilling attempts to utilize available resources while protecting the expected dispatch time of an older waiting job.

Potential advantages:

- Improved resource utilization.
- Greater consideration of waiting-job fairness.
- Additional flexibility when selecting eligible jobs.

Potential limitations:

- Increased implementation complexity.
- Additional scheduling state.
- Dependence on estimated completion times.
- Differences between predicted and actual completion times.

### Policy Comparison

| Characteristic | First Fit | Backfilling |
|---|---|---|
| Capacity-aware dispatch | Yes | Yes |
| Reduces head-of-line blocking | Yes | Yes |
| Uses estimated completion times | No | Yes |
| Explicitly protects older blocked jobs | No | Intended to |
| Implementation complexity | Lower | Higher |
| Additional scheduling state | Minimal | Required |

This comparison demonstrates that scheduling performance involves resource utilization, execution duration, fairness, and implementation complexity.

---

## 3.8 Comparison of Performance Evidence

| Metric | My Solution | Jaime's Solution | Ariana's Solution |
|---|---:|---:|---:|
| Scheduling policy | First Fit | Backfilling | First Fit |
| Baseline makespan | 42.707 s | 41.855 s | Not reported |
| Solution makespan | 37.473 s | 38.581 s | Not reported |
| Time saved | 5.234 s | 3.274 s | Not reported |
| Reported improvement | 12.26% | 7.82% | Not reported |

My First Fit implementation demonstrated a positive performance improvement, while Jaime's initial First Fit experiments produced slower results.

This was an important difference because it demonstrated that an apparently reasonable optimization does not necessarily produce consistent results across different experiments.

Although my reported percentage improvement was greater than Jaime's final reported improvement, the results do not establish that First Fit is universally superior to backfilling.

The benchmarks used independently generated workloads and may have been executed under different hardware and thread-scheduling conditions.

A direct comparison between First Fit and backfilling would require identical workloads under comparable execution conditions.

---

## 3.9 Feedback Exchanged

### Feedback Provided to Jaime Carrizales

After reviewing Jaime's investigation, I identified his backfilling implementation as an interesting alternative to First Fit scheduling.

Unlike Jaime, I addressed worker synchronization before correcting budget reservation and premature termination.

I shared that my First Fit implementation demonstrated a 12.26% improvement over Baseline while his initial First Fit experiments produced slower results.

This difference highlighted how scheduling performance can vary across workloads and execution environments.

I suggested comparing the average waiting times of IO-class and CPU-class jobs under backfilling.

Since backfilling attempts to protect older waiting jobs from unnecessary delays, class-specific waiting-time measurements could provide additional evidence regarding scheduling fairness beyond overall completion time.

I also acknowledged the value of investigating multiple scheduling strategies rather than accepting an implementation solely because the existing tests passed.

### Feedback Received from Jaime Carrizales

Jaime shared his technical investigation, including his implementation corrections, regression tests, scheduling experiments, and backfilling results.

I reviewed his work and provided technical feedback.

A follow-up was made on December 5, 2026. However, his individual feedback regarding my implementation had not been received at the time of finalizing this report.

Nevertheless, reviewing his investigation provided valuable insight into scheduling alternatives, performance variability, and potential fairness improvements.

### Feedback Provided to Ariana Alcantar

After reviewing Ariana's investigation, I noticed that we implemented similar corrections but approached the defects in different orders.

Ariana prioritized budget reservation, while I initially prioritized worker synchronization.

I identified her overlapping execution interval test as particularly valuable because multiple reserved worker slots do not necessarily establish that multiple workers are executing concurrently.

I suggested adding independent resource accounting tests to verify that:

- Worker capacity is reserved immediately upon dispatch.
- Budget is reserved immediately upon dispatch.
- Starting a job does not reserve resources twice.

I also suggested repeating the controlled performance comparison against Baseline to determine whether First Fit consistently improves makespan.

My controlled benchmark demonstrated a 12.26% improvement, but one experiment does not establish that the same improvement will occur under every workload.

### Feedback Received from Ariana Alcantar

Ariana reviewed my investigation and identified several strengths in my approach.

She appreciated that I established the original system's behavior before modifying the implementation.

Specifically, she identified the original results of:

- 11 passing tests.
- 6 failing tests.
- 203.48 seconds to complete 1,000 jobs.

She explained that these measurements established a useful starting point for evaluating the subsequent implementation improvements.

She also appreciated that I investigated the four identified problems separately and considered the advantages and disadvantages of alternative scheduling strategies.

Ariana identified three opportunities for improvement:

1. Include benchmark results for Separate Queues and Shortest Job First, if possible.

2. Provide additional explanation of how the 12.26% performance improvement was calculated.

3. Explain whether First Fit could cause CPU-class jobs to experience longer waiting times.

Her feedback encouraged me to further distinguish between improving overall completion time and establishing fairness across job classifications.

---

## 3.10 Application of Peer Feedback

### Investigation 1: Alternative Scheduling Policies

Ariana suggested benchmarking Separate Queues and Shortest Job First to strengthen the justification for selecting First Fit.

I evaluated this suggestion by reconsidering the advantages and limitations of each scheduling approach.

| Characteristic | First Fit | Separate Queues | Shortest Job First | Backfilling |
|---|---|---|---|---|
| Selection criteria | First eligible job | Job classification | Job duration | Capacity and estimated completion |
| Reduces head-of-line blocking | Yes | Potentially | Potentially | Yes |
| Implementation complexity | Low | Moderate | Moderate | Higher |
| Additional scheduling state | Minimal | Separate queues | Duration ordering | Completion estimates |
| Potential fairness concern | Expensive jobs | Lower-priority class | Longer jobs | Estimation accuracy |
| Implemented in my solution | Yes | No | No | No |
| Controlled improvement in my investigation | 12.26% | Not measured | Not measured | Not measured |

Separate Queues and Shortest Job First were considered conceptual alternatives rather than experimentally validated implementations.

Jaime's backfilling investigation provided an additional example of a scheduling policy that considers resource availability and waiting-job fairness.

However, his implementation was not directly benchmarked against mine using an identical workload.

I decided to retain First Fit because it:

- Directly addresses head-of-line blocking.
- Passed all 25 active tests.
- Demonstrated measurable performance improvement.
- Preserves the client's resource constraints.
- Maintains relatively low implementation complexity.

Implementing additional scheduling strategies would require further development, independent regression testing, and controlled performance experiments.

The current results support retaining First Fit but do not establish that it is universally superior to the other scheduling alternatives.

### Investigation 2: Performance Improvement Calculation

In response to Ariana's feedback, I expanded the explanation of the controlled benchmark calculation.

The benchmark compares Baseline and First Fit using the same generated workload of 1,000 jobs.

| Measurement | Result |
|---|---:|
| Baseline makespan | 42.707 seconds |
| First Fit makespan | 37.473 seconds |
| Time saved | 5.234 seconds |

The percentage reduction in makespan was calculated using the following formula:

```text
Percentage Improvement =
((Baseline Time - Solution Time) / Baseline Time) * 100

= ((42.707 - 37.473) / 42.707) * 100

= (5.234 / 42.707) * 100

= 12.26%
```

The result represents a 12.26% reduction in overall completion time relative to Baseline for the controlled workload.

This does not establish that First Fit will achieve the same improvement across every randomly generated workload.

### Investigation 3: CPU-Class Waiting-Time Fairness

Ariana raised the question of whether First Fit could cause CPU-class jobs to experience longer waiting periods.

I investigated this concern using the client's resource constraints and the scheduling logic of my implementation.

Consider the following available resources:

- Three available worker slots.
- Thirty available budget units.

The waiting queue contains:

| Queue Position | Job Classification | Budget Cost | Currently Eligible |
|---|---|---:|---|
| 1 | CPU | 35 | No |
| 2 | IO | 10 | Yes |
| 3 | IO | 10 | Yes |
| 4 | IO | 10 | Yes |

Under strict FCFS scheduling, the CPU-class job at the front of the queue prevents the subsequent IO-class jobs from executing.

Under First Fit scheduling, the three IO-class jobs can execute because their combined budget requirement fits within the available capacity.

```text
Available budget: 30 units

CPU job requirement: 35 units
Result: Continue waiting

IO job 1: 10 units
IO job 2: 10 units
IO job 3: 10 units

Total additional reservation: 30 units
```

Although First Fit improves resource utilization in this example, the older CPU-class job continues waiting.

If additional lower-cost jobs repeatedly become eligible before sufficient capacity becomes available, the CPU-class job may experience prolonged waiting.

This is a potential fairness limitation of First Fit.

The example demonstrates a possible scheduling behavior rather than a measured class-specific waiting-time result.

Possible future improvements include:

- Aging-based scheduling priority.
- Class-specific waiting-time measurements.
- Tracking maximum individual waiting times.
- Backfilling with estimated completion times.
- Protecting future capacity for older waiting jobs.

These approaches could improve fairness but would require additional implementation and testing.

### Investigation 4: Evaluating Jaime's Backfilling Approach

Jaime's investigation demonstrated that First Fit does not necessarily outperform Baseline under every workload.

His two initial First Fit experiments produced slower completion times.

He subsequently investigated longer-duration prioritization, higher-cost prioritization, and backfilling.

His final backfilling implementation demonstrated a 7.82% reduction in makespan.

This provided a useful contrast to my First Fit implementation, which demonstrated a 12.26% reduction during my controlled benchmark.

However, these results cannot establish which scheduling policy is superior because the benchmarks used independently generated workloads.

A meaningful comparison would require both policies to execute identical jobs under comparable conditions.

After reviewing Jaime's approach, I recognized that performance evaluation should consider more than overall completion time.

Additional measurements could include:

- Average IO-class waiting time.
- Average CPU-class waiting time.
- Maximum individual waiting time.
- Resource utilization.
- Performance consistency across repeated trials.

I decided to retain First Fit for the current submission because it satisfies the tested client requirements and provides a measurable performance improvement without requiring additional scheduling state.

Jaime's investigation nevertheless identified a valuable direction for future development.

### Final Decision Following Peer Review

After reviewing both classmates' investigations and evaluating the available feedback, I decided to retain the existing First Fit implementation.

Rather than making unnecessary changes to a validated implementation, I strengthened the documentation by:

- Expanding the performance improvement calculation.
- Explaining the potential waiting-time limitation of First Fit.
- Distinguishing tested scheduling strategies from conceptual alternatives.
- Acknowledging the limitations of independently generated workloads.
- Identifying additional fairness and performance measurements for future investigation.

No additional source-code changes were made as a result of this evaluation.

---

## 3.11 Reflection on Discourse

Reviewing Jaime's and Ariana's investigations helped me recognize that different debugging priorities can lead to similar functional corrections.

My investigation initially emphasized worker synchronization, while both classmates prioritized resource reservation.

Despite these differences, all three investigations recognized the importance of:

- Reserving resources immediately upon dispatch.
- Preventing premature manager termination.
- Releasing the receiver mutex before job execution.
- Reducing head-of-line blocking.
- Adding targeted regression tests.

Jaime's investigation demonstrated the value of continuing to explore alternatives when an initially reasonable scheduling strategy fails to produce the desired performance improvement.

His backfilling implementation introduced additional considerations involving estimated completion times and fairness toward older waiting jobs.

Ariana's investigation reinforced the importance of independently verifying the behavior that an implementation change is intended to establish.

Her feedback also encouraged me to explain my performance calculation more clearly and investigate whether First Fit could increase waiting times for expensive jobs.

One of the most important conclusions from this discourse is that improving overall completion time does not necessarily mean improving every individual job's experience.

A scheduling policy may improve makespan while increasing waiting time for certain job classifications.

This comparison strengthened my understanding of the relationship between correctness, performance, fairness, and implementation complexity.

I retained First Fit because the available evidence supports its use in the current implementation.

However, additional controlled experiments would be necessary to determine whether another scheduling strategy provides better performance or fairness under different workload conditions.

The discourse also reinforced the importance of communicating technical decisions and considering alternative perspectives during software development.

---

# Step 4: Reflections

## 4.1 Understanding Client Requirements

At the beginning of this investigation, I recognized several inconsistencies between the original developer's claims and the reported system behavior.

The developer claimed successful operation, but executing the original acceptance tests revealed six failures.

The client specification helped me distinguish between successful execution and actual compliance with functional requirements.

This experience reinforced the importance of treating client requirements as the foundation for evaluating software behavior.

In future projects, I would establish measurable acceptance criteria before implementing corrections or optimizations.

## 4.2 Understanding Concurrency

I initially questioned why the system appeared to use only one worker despite creating eight threads.

Investigating the receiver mutex helped me understand that concurrency depends on how synchronization is implemented, not simply how many threads exist.

The scoped receiver lock allowed workers to execute without preventing other workers from receiving jobs.

This understanding was strengthened by the independent regression test that verified overlapping execution intervals.

I can apply this lesson when investigating future systems that appear to have sufficient resources but fail to achieve expected parallel processing.

## 4.3 Understanding Resource Accounting

The original implementation treated dispatching and starting a job as though they were equivalent resource-allocation events.

Reviewing the client specification clarified that resources must be reserved as soon as the manager commits them to a job.

This distinction is particularly important when work is queued before execution begins.

The corrected resource lifecycle demonstrated the importance of separating committed resources from actively utilized resources.

This concept is applicable to infrastructure management, workload allocation, and concurrent service design.

## 4.4 Understanding Manager Termination

The termination defect demonstrated that a temporarily empty queue does not necessarily mean that a service has finished processing its workload.

The producer may still submit additional work.

The corrected termination condition helped me recognize that a concurrent system must distinguish between the absence of currently waiting work and confirmation that no future work will arrive.

This is a useful principle for asynchronous systems and producer-consumer architectures.

## 4.5 Understanding Performance Evidence

One of the most important discoveries occurred during scheduling optimization.

The independent First Fit workload completed slightly faster than corrected FCFS, but its average waiting and turnaround times increased.

Initially, this made the effectiveness of First Fit uncertain.

Reviewing the workload characteristics and using the client's controlled benchmark helped clarify why independently generated experiments should not be treated as equivalent.

The controlled benchmark demonstrated a 12.26% improvement for First Fit using identical generated jobs.

This taught me to distinguish between observed performance differences and conclusions supported by controlled experimentation.

In future performance investigations, I would identify which variables must remain consistent before comparing competing implementations.

## 4.6 Understanding Testing

The existing tests were valuable for identifying incorrect behavior, but they did not independently verify every corrected mechanism.

A workload can complete successfully even when its implementation contains concurrency or resource-accounting defects.

Adding targeted regression tests helped establish stronger evidence regarding:

- Concurrent execution.
- Resource reservation.
- Manager termination.
- Capacity-aware scheduling.
- Job integrity.

I learned that tests should be designed to verify a specific requirement rather than simply demonstrate that a program completes.

## 4.7 Understanding Maintainability

The original implementation contained informal comments that did not accurately explain important technical behavior.

During development, I improved comments describing synchronization decisions, resource accounting, and termination conditions.

Readable code and accurate comments are particularly important when another engineer must maintain or investigate an existing service.

I also used incremental Git commits to preserve the relationship between each identified problem, its correction, and the corresponding experimental evidence.

## 4.8 Reflection on Peer Comparison

The peer exchange demonstrated that different technical approaches can produce similar corrections while revealing different opportunities for improvement.

Jaime's investigation introduced backfilling as an alternative scheduling strategy and demonstrated that First Fit does not necessarily outperform Baseline in every experiment.

Ariana's feedback encouraged me to strengthen the explanation of my performance measurements and consider the potential waiting-time consequences of First Fit for CPU-class jobs.

Before the discourse, my primary optimization objective was reducing overall completion time.

After reviewing these alternative perspectives, I recognized that scheduling fairness is also an important performance consideration.

An implementation may reduce overall makespan while increasing waiting times for particular job classifications.

Although I retained First Fit, the peer review strengthened my justification for that decision and helped identify the limitations of my experimental conclusions.

In future systems programming investigations, I would incorporate repeated controlled experiments, class-specific waiting-time measurements, and fairness considerations earlier in the development process.

## 4.9 Remaining Uncertainties

Although the final implementation satisfies the tested requirements and demonstrates improved makespan, several questions remain open:

- Would First Fit consistently outperform Baseline over repeated workloads?
- Would backfilling provide better waiting-time fairness?
- Could an aging mechanism reduce prolonged waiting for expensive jobs?
- Would another queue structure reduce scheduling overhead?
- How do waiting-time distributions differ between IO-class and CPU-class jobs?

These questions do not invalidate the measured results.

They identify limitations of the current investigation and opportunities for future development.

## 4.10 Final Personal Reflection

This project demonstrated that solving a systems programming problem involves more than producing working code.

The investigation required understanding the specification, questioning existing assumptions, examining source-code behavior, evaluating test failures, implementing corrections, consulting available resources, comparing alternative approaches, and interpreting measured performance.

My professional experience in systems administration influenced the decision to establish original behavior before making changes.

This project extended that approach by requiring me to investigate the implementation details responsible for the observed system behavior.

The most valuable habit I developed was separating assumptions from evidence.

Instead of accepting that a program worked because it completed successfully, I learned to examine whether the implementation satisfied its resource constraints, concurrency guarantees, termination requirements, and performance objectives.

I can apply this approach to future software development and infrastructure investigations by establishing measurable acceptance criteria and validating each significant change before drawing conclusions.

---

# Appendix A: Final Validation

## A.1 Complete Development Test History

| Development Subcycle | Passed | Failed | Ignored | Test Time |
|---|---:|---:|---:|---:|
| Original implementation | 11 | 6 | 1 | 2.02 s |
| Worker concurrency | 12 | 5 | 1 | 2.03 s |
| Budget accounting | 14 | 3 | 1 | 0.58 s |
| Premature termination | 17 | 0 | 1 | 0.45 s |
| First Fit scheduling | 17 | 0 | 1 | 0.52 s |
| Expanded regression suite | 25 | 0 | 1 | 0.87 s |

The controlled performance benchmark was separately executed and passed.

## A.2 Consolidated Performance Results

| Implementation | Makespan |
|---|---:|
| Original defective FCFS | 203.48 seconds |
| Corrected FCFS | 42.16 seconds |
| First Fit independent run | 41.76 seconds |
| Controlled Baseline | 42.707 seconds |
| Controlled First Fit | 37.473 seconds |

### Observed Full-Workload Results

```text
Original FCFS  |########################################| 203.48 s
Corrected FCFS |########                                |  42.16 s
First Fit      |########                                |  41.76 s
```

The independently generated First Fit run demonstrated an observed reduction of 79.48% compared with the original implementation.

This comparison is not a controlled measurement of scheduling performance.

### Controlled Scheduling Comparison

```text
Baseline       |##############################| 42.707 s
First Fit      |##########################    | 37.473 s
```

The controlled benchmark demonstrated a 12.26% reduction in makespan.

## A.3 Final Test Coverage

| Metric | Original | Final |
|---|---:|---:|
| Registered tests | 18 | 26 |
| Active tests | 17 | 25 |
| Passed | 11 | 25 |
| Failed | 6 | 0 |
| Active test success rate | 64.71% | 100% |
| Independent regression tests | 0 | 8 |

## A.4 Client Requirement Verification

| Requirement | Validation Result |
|---|---|
| Complete 1,000 jobs | Passed in full workload and controlled benchmark |
| Maximum eight worker slots | Passed |
| Maximum 100 budget units | Passed |
| Concurrent worker execution | Passed regression test |
| Correct dispatch reservations | Passed regression tests |
| Prevent duplicate reservations | Passed regression test |
| Continue through arrival gaps | Passed |
| Complete submitted jobs exactly once | Passed workload and regression checks |
| Release reserved resources | Passed |
| Improve completion time | 12.26% controlled improvement |

---

# Appendix B: Repository Compliance

## B.1 Authorized File Changes

The previously completed Git audit confirmed that only the authorized source files and required documentation were added or modified.

| File | Modification |
|---|---|
| src/solution.rs | Corrected implementation and optimized scheduling |
| src/tests.rs | Appended eight independent regression tests |
| CYCLES.md | Added development documentation |

All other existing repository files remained unchanged at the audit.

## B.2 Verification Commands

### Modified Files

```powershell
git diff --name-status 6d5f4c0 HEAD
```

### Original Test Preservation

```powershell
git diff --numstat 6d5f4c0 HEAD -- src/tests.rs
```

### Commit History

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

## B.3 Audit Results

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

## B.4 Instructions for Reproducing Results

### Execute the Complete Test Suite

```powershell
cargo test --all-targets
```

### Execute Independent Regression Tests

```powershell
cargo test regression_
```

### Execute the Full Workload

```powershell
cargo run --release
```

### Execute the Controlled Performance Comparison

```powershell
cargo test --release compare_solution_with_baseline -- --ignored --nocapture
```

The workload configuration remains unchanged.

---

# Appendix C: Development Commit History

| Commit | Development Milestone |
|---|---|
| 20f34d8 | Original failures and performance investigation |
| b1356b5 | Worker mutex scope correction |
| d03beed | Budget reservation and resource accounting |
| 3995765 | Premature termination correction |
| f2fcf72 | First Fit scheduling implementation |
| 816347f | Controlled Baseline performance comparison |
| 8509b0e | Eight independent regression tests |
| 23a2d56 | Executive summary and technical conclusion |

Subsequent documentation refinements are recorded in the repository's Git history.

---

## Final Conclusion

The project successfully investigated and corrected the original implementation's worker synchronization, resource accounting, and termination defects.

First Fit scheduling was introduced to reduce head-of-line blocking without changing the client's fixed workload or resource constraints.

The final implementation passed all 25 active tests, including eight independent regression tests.

The controlled benchmark demonstrated that First Fit completed the same generated workload in 37.473 seconds compared with Baseline's 42.707 seconds.

This represents a measured completion time reduction of 12.26%.

The original client tests and Baseline implementation were preserved.

The peer discourse provided additional perspectives on debugging priorities, scheduling alternatives, regression testing, and performance fairness.

The investigation demonstrates the importance of understanding requirements, questioning assumptions, consulting appropriate resources, validating implementation changes, and using controlled experiments to support performance conclusions.

Although opportunities for additional optimization remain, the current implementation satisfies the tested client requirements and demonstrates measurable performance improvement.

---

**End of Report**