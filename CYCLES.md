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

# 2 Engage with the Problem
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

## Iteration 0 (Original Program)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_0/analytics/bottlenecks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_0/analytics/overview.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_0/analytics/tasks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_0/analytics/workers.png)

## Iteration 1
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_1/analytics/bottlenecks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_1/analytics/overview.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_1/analytics/tasks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_1/analytics/workers.png)

## Iteration 2
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_2/analytics/bottlenecks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_2/analytics/overview.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_2/analytics/tasks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_2/analytics/workers.png)

## Iteration 3
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_3/analytics/bottlenecks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_3/analytics/overview.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_3/analytics/tasks.png)
![image alt](https://github.com/evili11/rust_concurrency_final/blob/729192decffbd5c59ca82acc4dfcbf21811528f2/runs/iteration_3/analytics/workers.png)

# 3 Share with Two Peers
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

# 4 Reflect on what Changed
// Connect the uncertainties and stuck points to the information you encountered along the way. Describe the the connection that helped, such as a classmate's account. 
