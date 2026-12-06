# Final::Cycles

> ## Name: Adrian Torres Jr.
> ## Course: Systems Programming
> ## Instructor: Satzhan Sitmukhambetov
> ## Due Date: December 05, 2026

# 0 Perplexity
// Make observations, identify, and conclude that there is indeed a problem. Recognize that an existing code/program/etc. from your observations may have issues or inefficiencies and form questions to investigate.

### 0.1 Make some observations
After running the program for the first time, I observed the terminal reports that out of 18 tests ran, 10 pass, 7 fail, and one is ignored. 

**Reported Failures**
> engine::tests::bad_policy
>
> engine::tests::budget_wait
> 
> engine::tests::gap
> 
> engine::tests::wake
> 
> tests::cpu_budget_limits_expensive_tasks
> 
> tests::producer_follows_a_scheduled_arrival_time
> 
> tests::workers_accept_tasks_when_arrivals_are_slower_than_processing

### 0.2 Is there a problem?
Based on the initial observation, there is indeed some form of problem from the program that at least warrants investigation. The first question becomes what separates the 10 passing tests from the 7 failure and 1 ignored. Some other questions raised are why do some tests time out and what is the nature of the failure, as in is it related to resources, how tasks are sent, how tasks are received, or something else?

# 1 Comprehension
// Put the problem into a form you can see clearly. Identify what is given, what are the constraints, and what to improve. Supplement ideas with a sketch or table. 

### 1.1 What is the problem asking to solve?
After first reading the the README.md, as always, it skims and notes claims in the CLIENT.md. The program itself seems to be a job processing service with primary features of a job dispatch policy and task manager. It seems that a core aspect of the problem will be in determining which jobs should be dispatched next within the given resource constraints. To this end, all jobs should be dispatched and completed following the constraints to be stated without failure and then afterwards, the total time to completion can be reduced as a metric of optimization

### 1.2 What is given, what are the constraints?
The CLIENT.md establishes the following workload and work limitations:

| Setting | Value |
| --- | --- |
| Jobs per run | 1,000 |
| Job kinds | `Io` (about 70%, cost 10) and `Cpu` (about 30%, cost 35) |
| Durations | Random, exponential, mean 200 ms, at least 1 ms |
| Arrivals | Random gaps, exponential, mean 20 ms; the first job is due at time zero |
| Workers | 8 |
| Budget | 100 units |

This information, aside from their clearly stated values, help us extrapolate certain constraints limits not further stated. For example because we have a budget of 100 units and a CPU job costs 35 units, only two CPU jobs maximum can be queued at a given time because a third CPU job would exceed the budget of 100 units with 3 CPU jobs totaling 105 units. Some other constraints also include not editing certain files including src/client and src/main.rs as per the client's request to not change the workload and limits. Another limitation of editing allows changes to be made to only src/solution.rs and src/tests.rs as per CLIENT.md.

# 2 Engagement
// Turn your interpretations into a Rust program while you iterate between planning and trying. Reach the point of getting stuck noting what you can and cannot yet do.

### 2.1 Planning Phase
As an outline for the testing phase to begin the planning phase, I will examine the existing implementation of the code focusing on src/solutions.rs to understand its policy

**1. Examine existing Code**
Similar to step #1, I need to examine and understand the current code and solution policy and potentially what went wrong or what can be improved in the current iteration.

**2. Modifying the Code**
After understanding what went wrong or can be improved for the current iteration, I need to make the necessary corrections or improvements updating the iteration.

**3. Evaluate Performance**
Finally, I must evaluate the program's performance, that is correctness and completion time that optimizations have reduced or even increased in certain modes of failure.

### 2.2 Testing Phase
**Iteration 0** Original Program
This is the original implementation with no modifications made.

**Iteration 1** Pass All Tests
Fixes resource reservation and ensures all tests pass even if optimized. 

**Iteration 2** Improve Scheduling
Selects the oldest job that fits the available capacity to skip jobs that cannot fit.

**Iteration 3** Further Optimization
Selects the longest duration job from all that fit.

# 2.3 Testing Results

## Iteration 0 Test Pictures(Original Program)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_0/analytics/bottlenecks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_0/analytics/overview.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_0/analytics/tasks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_0/analytics/workers.png)

## Iteration 0 Test TXT Summary (Original Program)
Run: iteration_0
Chart reference limits: 8 workers; budget 100
Completed task records: 1000; monitor samples: 415
Job makespan: 41.616 s
Recorded elapsed time: 41.616 s
Throughput: 24.03 tasks/s

Wait: mean 10975.38 ms; median 10412.23 ms; p95 20645.29 ms; max 21551.00 ms
Mean execution: 208.87 ms
Mean turnaround: 11184.25 ms
Sampled peaks: 527 pending; 8 running; 100 budget units reserved

Class  Tasks  Actual mix  Mean wait (ms)  p95 wait (ms)  Mean turnaround (ms)
  Cpu    303       30.3%        11294.10       20450.20              11500.72
   Io    697       69.7%        10836.83       20703.15              11046.68

Worker  Tasks  Execution (ms)  Occupancy
     1    133        26897.68      64.6%
     2    124        25800.98      62.0%
     3    127        25487.39      61.2%
     4    129        25428.31      61.1%
     5    119        25898.13      62.2%
     6    124        25989.91      62.5%
     7    118        27949.52      67.2%
     8    126        25418.94      61.1%

Load while tasks arrive (what the workload asks for)
  Arrival rate 50.8 tasks/s (mean gap 19.7 ms); mean execution 208.9 ms
  Worker slots needed on average: 10.6 of 8 (133%)
  Budget needed on average: 185.4 of 100 (185%)
  If these average rates persist, incoming work exceeds aggregate capacity.
  Packing, dispatch order and bursts can still create queues; these estimates omit pre-start reservations.

Waiting-state estimates (first recorded arrival to last recorded finish)
  Classifications use executing-task costs; dispatch and pre-start reservations are unobserved.
  State                                                      Time  Non-exec worker-s
  Nothing awaiting start                                       1.3%         0.0
  All workers executing                                        4.1%         0.0
  No waiting task fits execution-only budget                  46.5%        42.6
  Possible head-of-line block: a later task fits              45.6%        74.8
  Oldest task fits; dispatch state unknown                     2.5%         3.5
  Non-exec worker-s = workers without recorded execution x time while any task awaited start.
  This can include reserved workers; it is not a measure of recoverable time or scheduler speedup.

Final snapshot: arrived 1000, dispatched 1000, started 1000, completed 1000
Remaining: pending 0, assigned 0, running 0, slots 0, budget 0

Wait = arrival to start. Turnaround = arrival to finish.
Occupancy = summed execution intervals / recorded elapsed time; not OS CPU utilization.
Monitor peaks are sampled and may miss short-lived peaks. Step lines connect snapshots.
Io and Cpu are scheduling classes; both perform CPU work.
Jobs can start and finish in a different order than they were dispatched.

## Iteration 1 Test Pictures
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_1/analytics/bottlenecks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_1/analytics/overview.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_1/analytics/tasks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_1/analytics/workers.png)

## Iteration 1 Test TXT Summary (Pass All Tests)
Run: iteration_1
Chart reference limits: 8 workers; budget 100
Completed task records: 1000; monitor samples: 1953
Job makespan: 195.704 s
Recorded elapsed time: 195.704 s
Throughput: 5.11 tasks/s

Wait: mean 83798.24 ms; median 84239.85 ms; p95 166412.89 ms; max 175514.88 ms
Mean execution: 195.64 ms
Mean turnaround: 83993.88 ms
Sampled peaks: 876 pending; 1 running; 35 budget units reserved

Class  Tasks  Actual mix  Mean wait (ms)  p95 wait (ms)  Mean turnaround (ms)
  Cpu    273       27.3%        85702.78      165402.73              85904.63
   Io    727       72.7%        83083.06      167163.83              83276.36

Worker  Tasks  Execution (ms)  Occupancy
     1     91        17460.44       8.9%
     2    130        25883.82      13.2%
     3    218        46005.13      23.5%
     4    100        18894.13       9.7%
     5    119        26403.86      13.5%
     6    120        21020.92      10.7%
     7     92        16517.47       8.4%
     8    130        23453.37      12.0%

Load while tasks arrive (what the workload asks for)
  Arrival rate 49.6 tasks/s (mean gap 20.2 ms); mean execution 195.6 ms
  Worker slots needed on average: 9.7 of 8 (121%)
  Budget needed on average: 165.4 of 100 (165%)
  If these average rates persist, incoming work exceeds aggregate capacity.
  Packing, dispatch order and bursts can still create queues; these estimates omit pre-start reservations.

Waiting-state estimates (first recorded arrival to last recorded finish)
  Classifications use executing-task costs; dispatch and pre-start reservations are unobserved.
  State                                                      Time  Non-exec worker-s
  Nothing awaiting start                                       0.1%         0.0
  All workers executing                                        0.0%         0.0
  No waiting task fits execution-only budget                   0.0%         0.0
  Possible head-of-line block: a later task fits               0.0%         0.0
  Oldest task fits; dispatch state unknown                    99.9%      1369.3
  Non-exec worker-s = workers without recorded execution x time while any task awaited start.
  This can include reserved workers; it is not a measure of recoverable time or scheduler speedup.

Final snapshot: arrived 1000, dispatched 1000, started 1000, completed 1000
Remaining: pending 0, assigned 0, running 0, slots 0, budget 0

Wait = arrival to start. Turnaround = arrival to finish.
Occupancy = summed execution intervals / recorded elapsed time; not OS CPU utilization.
Monitor peaks are sampled and may miss short-lived peaks. Step lines connect snapshots.
Io and Cpu are scheduling classes; both perform CPU work.
Jobs can start and finish in a different order than they were dispatched.

## Iteration 2
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_2/analytics/bottlenecks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_2/analytics/overview.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_2/analytics/tasks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_2/analytics/workers.png)

## Iteration 2 Test TXT Summary (Improve Scheduling)
Run: iteration_2
Chart reference limits: 8 workers; budget 100
Completed task records: 1000; monitor samples: 433
Job makespan: 43.354 s
Recorded elapsed time: 43.354 s
Throughput: 23.07 tasks/s

Wait: mean 6132.48 ms; median 2729.78 ms; p95 21633.15 ms; max 22360.52 ms
Mean execution: 194.48 ms
Mean turnaround: 6326.96 ms
Sampled peaks: 310 pending; 7 running; 100 budget units reserved

Class  Tasks  Actual mix  Mean wait (ms)  p95 wait (ms)  Mean turnaround (ms)
  Cpu    325       32.5%        14269.17       21960.79              14476.33
   Io    675       67.5%         2214.82        3181.21               2403.19

Worker  Tasks  Execution (ms)  Occupancy
     1    132        24363.71      56.2%
     2    123        25876.19      59.7%
     3    140        23230.10      53.6%
     4    127        24065.35      55.5%
     5    122        22606.06      52.1%
     6    117        25945.56      59.8%
     7    112        25666.52      59.2%
     8    127        22726.72      52.4%

Load while tasks arrive (what the workload asks for)
  Arrival rate 47.8 tasks/s (mean gap 20.9 ms); mean execution 194.5 ms
  Worker slots needed on average: 9.3 of 8 (116%)
  Budget needed on average: 173.3 of 100 (173%)
  If these average rates persist, incoming work exceeds aggregate capacity.
  Packing, dispatch order and bursts can still create queues; these estimates omit pre-start reservations.

Waiting-state estimates (first recorded arrival to last recorded finish)
  Classifications use executing-task costs; dispatch and pre-start reservations are unobserved.
  State                                                      Time  Non-exec worker-s
  Nothing awaiting start                                       0.6%         0.0
  All workers executing                                        0.0%         0.0
  No waiting task fits execution-only budget                  97.8%       148.8
  Possible head-of-line block: a later task fits               1.3%         1.2
  Oldest task fits; dispatch state unknown                     0.4%         0.7
  Non-exec worker-s = workers without recorded execution x time while any task awaited start.
  This can include reserved workers; it is not a measure of recoverable time or scheduler speedup.

Final snapshot: arrived 1000, dispatched 1000, started 1000, completed 1000
Remaining: pending 0, assigned 0, running 0, slots 0, budget 0

Wait = arrival to start. Turnaround = arrival to finish.
Occupancy = summed execution intervals / recorded elapsed time; not OS CPU utilization.
Monitor peaks are sampled and may miss short-lived peaks. Step lines connect snapshots.
Io and Cpu are scheduling classes; both perform CPU work.
Jobs can start and finish in a different order than they were dispatched.

## Iteration 3
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_3/analytics/bottlenecks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_3/analytics/overview.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_3/analytics/tasks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_3/analytics/workers.png)

## Iteration 3 Test TXT Summary (Further Optimization)
Run: iteration_3
Chart reference limits: 8 workers; budget 100
Completed task records: 1000; monitor samples: 402
Job makespan: 40.264 s
Recorded elapsed time: 40.265 s
Throughput: 24.84 tasks/s

Wait: mean 9975.03 ms; median 5829.94 ms; p95 32378.56 ms; max 38899.26 ms
Mean execution: 199.68 ms
Mean turnaround: 10174.71 ms
Sampled peaks: 553 pending; 8 running; 100 budget units reserved

Class  Tasks  Actual mix  Mean wait (ms)  p95 wait (ms)  Mean turnaround (ms)
  Cpu    291       29.1%        22860.38       37101.57              23049.25
   Io    709       70.9%         4686.40       19269.73               4890.52

Worker  Tasks  Execution (ms)  Occupancy
     1    124        25359.32      63.0%
     2    122        25073.77      62.3%
     3    127        24100.15      59.9%
     4    129        25344.95      62.9%
     5    113        25776.56      64.0%
     6    122        24764.19      61.5%
     7    134        25382.77      63.0%
     8    129        23874.61      59.3%

Load while tasks arrive (what the workload asks for)
  Arrival rate 51.3 tasks/s (mean gap 19.5 ms); mean execution 199.7 ms
  Worker slots needed on average: 10.2 of 8 (128%)
  Budget needed on average: 173.0 of 100 (173%)
  If these average rates persist, incoming work exceeds aggregate capacity.
  Packing, dispatch order and bursts can still create queues; these estimates omit pre-start reservations.

Waiting-state estimates (first recorded arrival to last recorded finish)
  Classifications use executing-task costs; dispatch and pre-start reservations are unobserved.
  State                                                      Time  Non-exec worker-s
  Nothing awaiting start                                       0.1%         0.0
  All workers executing                                       11.4%         0.0
  No waiting task fits execution-only budget                  86.5%       119.5
  Possible head-of-line block: a later task fits               1.6%         1.7
  Oldest task fits; dispatch state unknown                     0.5%         1.0
  Non-exec worker-s = workers without recorded execution x time while any task awaited start.
  This can include reserved workers; it is not a measure of recoverable time or scheduler speedup.

Final snapshot: arrived 1000, dispatched 1000, started 1000, completed 1000
Remaining: pending 0, assigned 0, running 0, slots 0, budget 0

Wait = arrival to start. Turnaround = arrival to finish.
Occupancy = summed execution intervals / recorded elapsed time; not OS CPU utilization.
Monitor peaks are sampled and may miss short-lived peaks. Step lines connect snapshots.
Io and Cpu are scheduling classes; both perform CPU work.
Jobs can start and finish in a different order than they were dispatched.

# 3 Discourse
// Share how you put together steps 1 and 2 including incomplete work with two or three classmates receiving their accounts of their own process. 

### 3.1 Classmate 1: Thomas Rendon
**Cycle 1: Fixing Worker Locking**

Attempt: I started by looking at why multiple workers were not able to run jobs at the same time.

Consultation: With the help of ChatGPT, I understood that the mutex was being held while a worker was processing a job, which prevented other workers from receiving jobs.

Implementation: I changed the code so the mutex releases before the worker starts processing the job. This allowed multiple workers to run at the same time.

**Cycle 2: Fixing Budget Reservation**

Attempt: I worked on figuring out why the program was going over the budget limit of 100.

Consultation: I learned that the budget was being reserved when a job started instead of when it was dispatched.

Implementation: I changed the budget reservation so the budget is counted as soon as a job is dispatched. This helped prevent the program from exceeding the budget limit.

**Cycle 3: Fixing Early Shutdown**

Attempt: I looked at why the scheduler was stopping even though more jobs were still coming.

Consultation: I understood that an empty queue does not always mean that all the jobs have arrived.

Implementation: I changed the stopping condition so the scheduler waits until the producer is finished and the queue is empty before stopping. After fixing these three bugs, all 17 active original tests passed.

**Cycle 4: Improving Scheduling**

Attempt: I changed the pop function from FIFO scheduling to first-fit scheduling. Instead of waiting for the first job in the queue, the scheduler looks for another job that fits the available capacity. However, my first benchmark showed that this method was slower than Baseline.

Consultation: After reviewing the results with ChatGPT, I noticed that smaller IO jobs were using the available budget and leaving a lot of CPU jobs waiting toward the end. I tried prioritizing CPU jobs and then prioritizing longer CPU jobs, but both methods were still slower than Baseline in the benchmarks.

Implementation: I changed the pop function again to prioritize longer CPU jobs and reserve budget space for expensive jobs when needed. This allowed CPU jobs to start sooner instead of constantly being delayed by smaller jobs. My final benchmark showed an improvement of 5.65%.

**Performance Experiments**

| Method | Baseline | Solution | Time Saved |
| --- | --- | --- | --- |
| First fit | 42.946s | 44.963s | -4.70% |
| CPU priority | 40.465s | 41.909s | -3.57% |
| Longest CPU jobs first | 41.557s | 43.661s | -5.06% |
| Reserved CPU capacity | 38.324s | 36.159s | +5.65% |

The first three methods were slower than Baseline. My final method showed an improvement of 5.65%. Each comparison used matching workloads, but the workloads varied between experiments.

**Cycle 5: Testing My Solution**

Attempt: I wanted to make sure my changes worked correctly and did not cause any new problems.

Consultation: I reviewed what needed to be tested, including worker concurrency, budget reservation, scheduling, and making sure all jobs completed correctly.

Implementation: I added five of my own tests without changing the original client tests. After running all the tests with my final solution, I got 22 passed and 0 failed.

**Tests Added**

| Test | Purpose |
| --- | --- |
| smaller_job_can_run_first | Checks if a smaller job can run when a bigger job does not fit. |
| manager_waits_for_more_jobs | Checks if the manager waits for more jobs. |
| workers_can_run_together | Checks if multiple workers can run at the same time. |
| budget_reserved_once | Checks if the budget is only reserved once. |
| mixed_jobs_finish_correctly | Checks if different types of jobs complete within the limits. |

**Test Results**

| Stage | Passed | Failed | Ignored |
| --- | --- | --- | --- |
| Before fixes | 10 | 7 | 1 |
| After fixing bugs | 17 | 0 | 1 |
| Final solution | 22 | 0 | 1 |

### 3.2 Classmate 2: Pedro Gomez
--Attempt 1-- I tried checking the Rust and Cargo versions as well as trying to run the tests in my Codespace but ran into issues as they resulted in "command not found" errors.

--Consult 1-- I quickly asked ChatGPT to find what I need to install for my extensions since I usually install extensions for java and dart projects.

--Implement 1--

I then set up my Codespace to able to get the rust program working.

--Attempt 2-- I ran cargo test --all-targets before making any changes to the original code.

Test Results: 10 Passed, 7 failed, 1 ignored.

--Attempt 3-- I ran cargo run --release to see how long the original program takes to complete all 1,000 jobs.

The results were:

Completed jobs: 1000/1000 Total completion time: 201.01 seconds Average wait time: 89342.03 ms Average turnaround time: 89542.94 ms Peak reserved slots: 8/8 Peak budget: 35/100 Final reserved slots: 0 Final budget: 0

Although the jobs were able to complete, the program did take a while to finish and only reached a peak budget of 35 our of 100.

--Attempt 4-- I tried running the comparison tests to see how the current solution performs against the baseline. However, the test was ignored and did not run.

-- Consultation 2-- I asked ChatGPT about the results from the tests and it did confirm that the jobs are executing one at a time instead of concurrently resulting in the long run time.

It also helped me run the comparison test by using --ignored flag

--Implementation 2-- I ran the comparison test cargo test --release compare_solution_with_baseline -- --ignored --nocapture

The results: Baseline: 211.193 seconds Solution: 211.181 seconds Time saved: 0.01% Test result: Passed

The results show that the current solution is barely any faster than the baseline.

# 4 Reflections
// Connect the uncertainties and stuck points to the information you encountered along the way. Describe the the connection that helped, such as a classmate's account. 

Overall this problem was satisfying to work on due to the given code and resources provided that provide convenience whether it be for instant test results or generating various charts and graphs that provide visuals a terminal output generally do not provide. Due to having these features readily available, my plan was to design each iteration around a core upgrade so that in theory each iteration would have a visual to accompany that would almost exaggerate the improvements so that they are visually distinct. One realization was that the random workloads may or may not obfuscate these visual results and one way to mitigate that would be to take many test runs so that any statistical outliers as a result of the randomness can get averages out. Pedro explains how small mistakes can snowball, such as holding a lock longer than necessary, can have a major impact on performance and how just because a program's test returns pass does not mean that the program is working correctly because some issues may only appear under certain conditions and adding tests helped him identify those less obvious problems. All our work flows were similar enough where we focus on similar categorical upgrades on each iteration and Thomas also had the same one as I where the focus was improving the scheduling. Thanks to my classmates, I was able to successfully avoid some of the pitfalls they mentioned and warned about and also learn the distinction between fixing bugs and improving performance.
