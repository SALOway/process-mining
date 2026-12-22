# The alpha miner

The alpha miner (α-algorithm) discovers a Petri net from a simple event log (Sect. 
6.2 of the book). It is not a practical tool for real-life data: it ignores 
frequencies and has known blind spots. But it is the classic introduction to 
discovery, many later algorithms build on its ideas, and its behaviour is 
completely specified, which makes it a good first algorithm for a library that 
cares about correctness.

This document explains the algorithm, walks through an example, lists where this 
implementation differs from the book and why, and shows where the algorithm fails.

## The idea: ordering relations

The algorithm only looks at which activity *directly follows* which. For a log L 
and activities a, b (Definition 6.3):

| Relation | Name             | Holds when                          |
| :------- | :--------------- | :---------------------------------- |
| a >L b   | directly follows | b comes right after a in some trace |
| a →L b   | causality        | a >L b and not b >L a               |
| a ‖L b   | parallel         | a >L b and b >L a                   |
| a #L b   | choice           | neither a >L b nor b >L a           |

For any pair exactly one of a →L b, b →L a, a ‖L b, a #L b holds, so the relations 
of a log fit into a matrix, its *footprint*. For L1 = [⟨a, b, c, d⟩³, ⟨a, c, b, 
d⟩², ⟨a, e, d⟩] (Table 6.1 of the book):

|       |  a  |  b  |  c  |  d  |  e  |
| :---- | :-: | :-: | :-: | :-: | :-: |
| **a** |  #  |  →  |  →  |  #  |  →  |
| **b** |  ←  |  #  |  ‖  |  →  |  #  |
| **c** |  ←  |  ‖  |  #  |  →  |  #  |
| **d** |  #  |  ←  |  ←  |  #  |  ←  |
| **e** |  ←  |  #  |  #  |  →  |  #  |

Note the diagonal: a #L a means that a never directly follows itself.

These relations reveal patterns (Fig. 6.4): a → b alone is a sequence; a → b, a → c 
with b # c is a choice after a; a → b, a → c with b ‖ c is a parallel split.

## The algorithm

The book defines α(L) in eight steps (Definition 6.4):

```text
1. T_L = activities that occur in L                    → transitions
2. T_I = activities that start some trace               → after the source
3. T_O = activities that end some trace                 → before the sink
4. X_L = all pairs (A, B) of non-empty sets with
         a →L b   for every a ∈ A, b ∈ B
         a1 #L a2 for every a1, a2 ∈ A   (a1 = a2 included)
         b1 #L b2 for every b1, b2 ∈ B   (b1 = b2 included)
5. Y_L = the maximal pairs of X_L
6. P_L = one place p(A,B) per pair in Y_L, plus a source i_L and a sink o_L
7. F_L = arcs a → p(A,B) for a ∈ A, p(A,B) → b for b ∈ B,
         i_L → t for t ∈ T_I, t → o_L for t ∈ T_O
8. α(L) = (P_L, T_L, F_L)
```

Steps 4 and 5 are the core. A pair (A, B) says: "after any activity of A, one of 
the activities of B follows". The activities of A must exclude each other (choice), 
and so must those of B. Each maximal pair becomes one place.

## Worked example: L1

Steps 1 to 3 give T_L = {a, b, c, d, e}, T_I = {a}, T_O = {d}. From the footprint, 
step 4 finds ten pairs:

```text
X_L1 = ({a},{b})  ({a},{c})  ({a},{e})  ({a},{b,e})  ({a},{c,e})
       ({b},{d})  ({c},{d})  ({e},{d})  ({b,e},{d})  ({c,e},{d})
```

({a},{b,c}) is not among them because b ‖ c. Step 5 removes every pair contained in 
a larger one, for example ({a},{b}) ⊂ ({a},{b,e}):

```text
Y_L1 = ({a},{b,e})  ({a},{c,e})  ({b,e},{d})  ({c,e},{d})
```

With the source and the sink this gives six places and fourteen arcs. The example 
program prints exactly this net:

```text
$ cargo run --example alpha -- data/sample-01.csv
start: {} → {a}
   p1: {a} → {b, e}
   p2: {a} → {c, e}
   p3: {b, e} → {d}
   p4: {c, e} → {d}
  end: {d} → {}
```

After a, one token goes to p1 and one to p2. Either e consumes both (e takes from 
p1 and p2), or b and c consume one each, in any order. d then needs a token in p3 
and in p4.

## How this implementation differs from the book

The result is the book's α(L); the way it is computed, and what happens around it, 
differ in a few deliberate points.

### Place candidates are grown, not enumerated

Read literally, step 4 considers every pair of non-empty subsets of T_L: about 4ⁿ 
pairs for n activities, which is hopeless beyond a dozen activities.

The book also notes (right after listing X_L1 in Sect. 6.2.2) that X_L is closed 
under taking sub-pairs: if (A, B) ∈ X_L, then every (A′, B′) with non-empty A′ ⊆ A 
and B′ ⊆ B is in X_L too. The implementation uses this:

1. start from all pairs ({a}, {b}) with a → b (and a # a, b # b);
2. repeatedly try to add one activity to A or to B, keeping the pair valid;
3. stop when nothing new appears; this is X_L;
4. keep the pairs that are not contained in another pair; this is Y_L.

Every valid pair can be reached this way: remove its elements one at a time and 
every intermediate pair is still valid, down to a single causal pair. So the result 
equals the book's X_L, while only valid pairs are ever built. In the worst case X_L 
itself can still be exponential; the improvement is in not generating the invalid 
ones.

Finding the maximal pairs is a constrained maximal biclique problem: (A, B) is a 
complete bipartite subgraph of the causality relation whose sides are independent 
sets of the choice relation. A dedicated biclique enumeration algorithm could 
replace steps 2 to 4 later; the current version is the simplest correct one.

### a # a is checked explicitly

Step 4 requires a1 #L a2 for all a1, a2 ∈ A, and that includes a1 = a2: an activity 
that directly follows itself (a self-loop) cannot be in any place. The earlier 
prototype of this project did not check this. On L7 (below) it therefore connected 
the looping activity, where the book's algorithm leaves it disconnected. The test 
`activities_with_a_self_loop_get_no_candidates` and the end-to-end test for L7 
guard this.

### Input, output and errors

- **Input.** The algorithm takes an `EventLog` and an explicit `ActivityKey` and 
  builds the simple event log itself (Definition 5.5). The book assumes every trace 
  has at least one event; an empty trace here is an error 
  (`AlphaError::EmptyTrace`), as is an empty log, instead of a panic or a silently 
  strange net.
- **Output.** An `AcceptingPetriNet`: the net plus one token in the source as 
  initial marking and one token in the sink as final marking. Transitions are 
  labelled with the activity names; places are unnamed, because names are 
  presentation.
- **Determinism.** Transitions appear in order of first occurrence of their 
  activity in the log; places are sorted; the source comes first and the sink last. 
  The same log always gives the same net.

## Limitations, and the tests that pin them down

The book discusses where the basic algorithm fails (Sect. 6.2.3). The end-to-end 
tests in `tests/alpha.rs` check that this implementation fails in exactly the 
documented way. That is intentional: a "fix" would make it a different algorithm 
(such as α+), which should be a separate module.

Correct results, as the book presents them:

- L1 gives N1: `l1_gives_n1`.
- L2 gives N2, with loops of three activities: `l2_gives_n2`.
- L3 gives N3, a loop around parallel activities: 
  `l3_gives_n3_with_a_long_loop_around_parallel_activities`.
- L4 gives N4, with several start and end activities: 
  `l4_gives_n4_with_several_start_and_end_activities`.
- L5 gives N5, with Y_L exactly as listed in the book: `l5_gives_n5`.

Documented failures:

- L6, implicit places: `l6_gets_implicit_places`.
- L7, a loop of length one: `l7_disconnects_a_loop_of_length_one`.
- L8, a loop of length two: `l8_disconnects_a_loop_of_length_two`.
- L9, a non-local dependency: `l9_loses_the_non_local_dependency`.

**Implicit places (L6).** For L6 = [⟨a, c, e, g⟩², ⟨a, e, c, g⟩³, ⟨b, d, f, g⟩², 
⟨b, f, d, g⟩⁴] the net is correct but needlessly complex: g gets four input places, 
two of which are redundant. The algorithm cannot tell which (Fig. 6.9).

**Loops of length one (L7).** In L7 = [⟨a, c⟩², ⟨a, b, c⟩³, ⟨a, b, b, c⟩², ⟨a, b, 
b, b, b, c⟩] b follows itself, so b ‖ b, and b fits into no place. The transition b 
ends up disconnected: the net would allow b at any time (Fig. 6.10).

**Loops of length two (L8).** In L8 = [⟨a, b, d⟩³, ⟨a, b, c, b, d⟩², ⟨a, b, c, b, 
c, b, d⟩] b and c follow each other, which looks exactly like parallelism. c gets 
no place and is not on any path from source to sink (Fig. 6.12). Loops of three or 
more activities are fine: there the relations of a loop and of parallel activities 
differ.

**Non-local dependencies (L9).** In L9 = [⟨a, c, d⟩⁴⁵, ⟨b, c, e⟩⁴²] the choice 
between d and e is decided by the earlier choice between a and b. The algorithm 
only sees direct succession, so it produces N4, which also allows ⟨a, c, e⟩ and ⟨b, 
c, d⟩ (Fig. 6.6 and Fig. 6.14). The test checks α(L9) = α(L4).

**Noise and incompleteness.** Frequencies are ignored: one rare trace changes the 
footprint as much as a thousand common ones. And the log has to contain every 
possible direct succession at least once, otherwise the relations are wrong. These 
are properties of the algorithm, not of the implementation (Sect. 6.4.2).

**Not always a WF-net.** As L7 and L8 show, the result is not always a workflow net 
(footnote 1 in Sect. 6.2.2). The library returns the net as the algorithm defines 
it and does not try to repair it.

## Where this lives in the code

- `alpha::discover`: the entry point.
- `Footprint` in the private module `alpha::footprint`: the directly-follows matrix 
  with the causality and choice tests.
- `candidates` and `maximal` (private functions in `alpha`): steps 4 and 5.
- `src/alpha.rs` tests: X_L and Y_L of L1 and L5 against the sets printed in the 
  book. `src/alpha/footprint.rs` tests: the footprint of L1 against Table 6.1.
