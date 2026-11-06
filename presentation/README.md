# OSTEP concurrency presentation

LaTeX Beamer presentation: **[ostep.pdf](ostep.pdf)** (44 frames), introducing OSTEP Chapters 27, 28, and 30, with background from Chapters 26 and 29.

- [ostep.tex](ostep.tex): main source; chapter content is in `sections/`.
- [notes.pdf](notes.pdf): speaker notes, assumptions, failure schedules, and sources, one page per frame.
- [short.pdf](short.pdf): 12 selected frames for a six-minute introduction, followed by two minutes of Q&A.
- [sources.md](sources.md): primary references and source distinctions.
- `preview/`: generated slide images and contact sheets, recreated by `build.sh` and excluded from version control.

Allow roughly **30–40 minutes** for the full deck, depending on how carefully the code and interleavings are explained. Use the short selection for a six-minute introduction and the full deck for study and reference.

## Structure

| Frames | Requested topic |
|---|---|
| 1–3 | Title, contents, original OSTEP Figure 26.1 memory model |
| 4–7 | POSIX section title, create/join, mutex, condition variable |
| 8–10 | Lock section title, evaluation metrics, load/store failure |
| 11–12 | Peterson's algorithm and relaxed-memory failure |
| 13–15 | Test-and-set, other atomic primitives, ticket lock and spinning |
| 16–19 | Yield, queued acquisition/handoff, early-wakeup race and `setpark` |
| 20–24 | OSTEP's three-part futex mutex, two-phase comparison, futex identity/kernel waiting diagram |
| 25–26 | Modern mutex contracts and priority inheritance |
| 27–28 | Coarse list lock and hand-over-hand locking figures |
| 29–33 | CV title, textbook spin wait, correct join, no persistent state, no lock |
| 34–38 | Producer/consumer model, broken `if`, Mesa/Hoare, broken one-CV `while`, correct two-CV `while` |
| 39–40 | Covering-condition failure, broadcast fix, and extra wakeup cost |
| 41–43 | Language waiting contracts, C++20 atomic waiting, JDK 24 virtual-thread change |
| 44 | Thank you and Q&A |

## Six-minute route

`short.tex` selects frames from the same source; it does not duplicate slide content. This route introduces the central ideas and omits the detailed lock families and CV failure progression.

| Short frame | Topic | Talk time |
|---|---|---|
| 1 | Title | 0:05 |
| 2 | Contents | 0:05 |
| 3 | Memory model: shared code/heap, per-thread stacks | 0:30 |
| 4 | Create/join: function, data, lifetime | 0:35 |
| 5 | Safety, fairness, performance | 0:20 |
| 6 | Test-and-set: atomic but unfair | 0:30 |
| 7 | Futex: user word and conditional kernel wait | 0:35 |
| 8 | CV join: state + lock + atomic wait | 0:45 |
| 9 | One-slot producer/consumer model | 0:35 |
| 10 | Broken `if`: an item can be taken first | 0:45 |
| 11 | Two CVs + `while`: wait for the right predicate | 0:55 |
| 12 | Thank you / audience questions | 2:00 |

The talk allocations total 5:40, leaving 20 seconds for transitions before the two-minute Q&A. Rehearse once with a timer; put code details in spoken explanation rather than adding slide text.

## Build

Install [Tectonic](https://tectonic-typesetting.github.io/book/latest/installation/), then run these commands from the repository root:

```sh
python3 -m pip install -r presentation/requirements.txt
./presentation/build.sh
```

Or set `TECTONIC=/path/to/tectonic` before running the build script. Tectonic downloads its TeX packages on the first build. The script builds the full slides, notes, short selection, and full-deck previews. Compiler logs and intermediates are kept in the ignored `build/` directory.

Run `make -C presentation clean` from the repository root to remove build intermediates, previews, and example executables. The three presentation PDFs are retained in version control.

## Conventions

- White background, black text, no footer, navigation icons, or overlays.
- Notes carry sources and qualifications so the projected slides stay sparse.
- Book-style atomic pseudocode is explicitly distinguished from portable C/C++.
- Broken examples are labeled; initialized state and omitted scaffolding are explained in notes.
- Textbook examples retain OSTEP's function names, pointer fields, `Pthread_*` wrappers, and primitive return conventions; comments and nonessential scaffolding are abridged.
- The futex code follows OSTEP Figure 28.10's historical NPTL bit-31/count algorithm. It is not a claim about every current libc.
- The textbook `volatile done` spin example is labeled illustrative; `volatile` does not provide valid C thread synchronization. Modern C++ APIs appear in their own section.
- Fairness claims distinguish queue admission order, scheduler progress, and starvation.
- The original Figure 26.1 panels and extraction metadata are in `assets/`.
