# Sources and technical scope

## Textbook

Remzi H. Arpaci-Dusseau and Andrea C. Arpaci-Dusseau, *Operating Systems: Three Easy Pieces*.

| Chapter | Material used |
|---|---|
| [26: Concurrency: An Introduction](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-intro.pdf) | Original Figure 26.1 panels: one address space, shared code/heap, multiple stacks. Images are direct crops, not redrawn figures. |
| [27: Interlude: Thread API](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-api.pdf) | API-design crux; create/join signatures; argument/return lifetimes; mutex/CV interfaces. |
| [28: Locks](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-locks.pdf) | Correctness/fairness/performance; flag failure; Peterson; test-and-set; CAS, LL/SC, fetch-and-add; ticket locks; yield; queued park/setpark; futexes; two-phase waiting; priority inversion. |
| [29: Lock-based Concurrent Data Structures](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-locks-usage.pdf) | Coarse locked list and hand-over-hand locking. This is a targeted addition, not coverage of the whole chapter. |
| [30: Condition Variables](https://pages.cs.wisc.edu/~remzi/OSTEP/threads-cv.pdf) | Join progression; missing state and missing mutex; producer/consumer `if` failure; Mesa semantics; single-CV `while` failure; two-CV correction; covering conditions and broadcast. |

The chapter sequence and failure examples follow OSTEP. Captions, explanations, and code are abridged or adapted, rather than presented as verbatim reproductions of complete chapters. Per-frame notes identify relevant figures/sections.

## Standards, architecture, and operating-system contracts

- [POSIX mutex locking](https://man7.org/linux/man-pages/man3/pthread_mutex_lock.3p.html): ownership, synchronization, scheduling-dependent selection; no universal FIFO guarantee.
- [POSIX condition wait](https://man7.org/linux/man-pages/man3/pthread_cond_wait.3p.html): enter with the mutex held, atomic release-and-block, reacquisition, predicate rechecking, spurious wakeups. These Linux man-pages reproduce the POSIX specification.
- [C11 draft N1570](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n1570.pdf), §§5.1.2.4 and 7.17: ordinary data races are undefined; atomics and memory ordering. The slides preserve the book's illustrative `volatile` spin example, with a visible caveat and notes explaining that it is not valid C thread synchronization.
- [Arm memory ordering](https://support.arm.com/documentation/102336/0100/Memory-ordering): weakly ordered memory and synchronization.
- [Intel SDM, Volume 3A](https://www.intel.com/content/dam/www/public/us/en/documents/manuals/64-ia-32-architectures-software-developer-vol-3a-part-1-manual.pdf), §8.2.3.4: stores may appear reordered with later loads to different locations. The Peterson failure trace is a hardware illustration, not a valid execution claim for data-racy C.
- [Linux futex(2)](https://man7.org/linux/man-pages/man2/futex.2.html): user-space 32-bit word, atomic expected-value compare-and-block, shared mappings, kernel use on contention, and PI futex operations.
- [Linux FUTEX_WAKE](https://man7.org/linux/man-pages/man2/FUTEX_WAKE.2const.html): wake up to the requested count; no guarantee about which waiter is chosen.
- [Kernel locking documentation](https://docs.kernel.org/kernel-hacking/locking.html), `get_futex_key`: private identity uses address space/address; shared identity uses shared backing and offset. The diagram shows logical key matching, not a dedicated FIFO kernel queue permanently allocated for each word.

The futex code now follows **OSTEP Figure 28.10**, split into three consecutive frames. It retains `mutex_lock`, `atomic_bit_test_set(mutex, 31)`, `atomic_increment`, `atomic_decrement`, `v = *mutex`, `futex_wait(mutex, v)`, `atomic_add_zero(mutex, 0x80000000)`, and `futex_wake(mutex)`. The high bit records ownership; the lower bits count registered slow-path contenders, not exactly the threads asleep in the kernel. `atomic_add_zero` returns whether the resulting word is zero. The old three-state rewrite and Boolean `CAS` convention have been removed. The book's historical atomic-word and helper assumptions still apply; this is not portable ordinary C or a claim about every current libc.

Code-fidelity conventions: Chapter 27 retains real lowercase POSIX declarations, then introduces OSTEP's capitalized error-checking wrappers with Figure 27.4. Ticket locks retain `lock->ticket`, `lock->turn`, and `myturn`. Queued locks retain `m->flag`, `m->guard`, `m->q`, `gettid()`, and direct `unpark(queue_remove(m->q))` handoff; the book's subsequent `setpark()` correction is integrated and explained. Chapter 30 retains `thr_exit`, `thr_join`, `done`, `m`, `c`, and the original producer/consumer names and repeated-worker loops. Figure 29.8's list lookup keeps its single cleanup path, using capitalized wrappers consistently with Chapter 27 (the book prints lowercase calls in that figure). Comments and peripheral setup/printing may be abridged; notes identify hypothetical or incomplete interfaces.

## Language and runtime examples

- [C++ mutex contracts](https://eel.is/c++draft/thread.mutex) and [lock guards](https://eel.is/c++draft/thread.lock.guard): mutex ownership and RAII wrappers are separate abstractions.
- [C++ condition variables](https://eel.is/c++draft/thread.condition.condvar): predicate waits, atomic unlock/wait, reacquisition.
- [C++ atomic waiting](https://eel.is/c++draft/atomics.wait) and [atomic operations](https://eel.is/c++draft/atomics.types.operations): C++20 wait/notify, persistent atomic state, default sequentially consistent operations with release/acquire publication, transient ABA limitation. The linked working draft is live; no portable futex implementation is promised.
- [Rust Mutex](https://doc.rust-lang.org/std/sync/struct.Mutex.html) and [Condvar](https://doc.rust-lang.org/std/sync/struct.Condvar.html): guards, wait/while predicates, reacquisition, and spurious wakeups.
- [Java ReentrantLock](https://docs.oracle.com/en/java/javase/26/docs/api/java.base/java/util/concurrent/locks/ReentrantLock.html): optional fairness, scheduling qualification, and untimed `tryLock()` barging.
- [Java Condition](https://docs.oracle.com/en/java/javase/26/docs/api/java.base/java/util/concurrent/locks/Condition.html): lock-associated wait protocol and predicate rechecks. Specialized implementations may document additional semantics.
- [Python Condition](https://docs.python.org/3/library/threading.html#condition-objects): lock ownership, `wait_for` and predicate checking.
- [JDK 24 migration changes](https://docs.oracle.com/en/java/javase/24/migrate/significant-changes-jdk-24.html) and [virtual threads guide](https://docs.oracle.com/en/java/javase/24/core/virtual-threads.html): JDK 24 removes synchronized-monitor pinning. Blocking can release a carrier; parking does not generally release application locks. This is a version-specific example, not a claim that every operation unmounts a virtual thread.

## Historical convention

Hoare-style immediate monitor handoff is contrasted with Mesa-style deferred notification, following OSTEP's explanation. The original models are Hoare's *Monitors: An Operating System Structuring Concept* (1974) and Lampson/Redell's *Experience with Processes and Monitors in Mesa* (1980). Those dates identify the papers, not the invention date of every related interface.
