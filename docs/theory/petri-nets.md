# Petri nets

The alpha miner produces a *Petri net*: a process model that can express sequence, 
choice, parallelism and loops, and that has precise rules for which steps may 
happen next. This document covers the part of the theory the library uses (Sect. 
3.2 of the book).

## Places, transitions, arcs

A Petri net N = (P, T, F) has two kinds of nodes and arcs between them (Definition 
3.2):

- **transitions** T: the steps of the process, drawn as boxes;
- **places** P: conditions between steps, drawn as circles;
- **arcs** F ⊆ (P × T) ∪ (T × P): an arc always connects a place to a transition or 
  a transition to a place, never two nodes of the same kind.

For a node x, •x is the set of its input nodes and x• the set of its output nodes. 
For a place p, •p are the transitions with an arc into p, and p• the transitions 
with an arc out of it.

## Tokens and markings

The structure says which steps can follow which, but not where a running case is at 
the moment. For that, places hold *tokens*, drawn as black dots. A token in a place 
means that the condition the place stands for currently holds, such as "the order 
is accepted and waits for payment". While a case runs, tokens move through the net; 
the net itself never changes. A place may hold more than one token.

The examples on this page use the following net, with places in parentheses:

```text
            ┌──► (p1) ──► b ──► (p3) ──┐
(start) ──► a                          ├──► d ──► (end)
            └──► (p2) ──► c ──► (p4) ──┘
```

The distribution of tokens over the places is the *marking*: how many tokens each 
place holds, formally a multiset over P. The marking is the state of the net. The 
book writes it like a multiset: [start] is one token in `start`, [p1, p2] one token 
in each of `p1` and `p2`. A net together with a marking is a *marked* Petri net.

## The firing rule

The marking changes only when a transition *fires*. The firing rule (Definition 
3.3) says when that is possible and what it does:

- a transition t is **enabled** if every input place of t holds at least one token;
- an enabled transition may **fire**: it takes one token from each input place and 
  puts one token into each output place.

In the example net, a token in `start` enables `a`; firing `a` puts one token into 
each of `p1` and `p2`, which enables `b` and `c` at the same time: they are 
parallel.

`d` has two input places, so it waits until both `b` and `c` have fired. A place 
with several output transitions expresses a choice instead: whichever transition 
fires first takes the token.

## Labelled nets and silent transitions

In process mining, transitions represent activities, so each transition carries a 
label: a *labelled* Petri net N = (P, T, F, A, l) with a labelling function l: T → 
A (Definition 3.4). Several transitions may share a label. A transition labelled τ 
is *silent*: it changes the state but leaves no event in the log.

## Workflow nets

A *workflow net* (WF-net, Definition 3.6) models the life-cycle of a single case:

- one *source* place i with no input arcs: a case starts with one token there;
- one *sink* place o with no output arcs: a case is complete when one token is 
  there;
- every node lies on a path from i to o.

A WF-net is *sound* (Definition 3.7) when every case can always complete, completes 
cleanly (nothing left behind when the token reaches o) and every transition can 
fire in some run. The alpha miner aims at WF-nets, but does not always produce one; 
see the limitations in [alpha-miner.md](alpha-miner.md).

## Accepting Petri nets

A model passed from discovery to conformance checking needs to say where a case 
starts and where it ends. This library therefore uses an *accepting* Petri net: a 
labelled net with an initial marking (one token in the source) and a final marking 
(one token in the sink).

## Where this lives in the code

- `petri::PetriNet`: places, transitions and arcs. Places and transitions have 
  distinct id types (`PlaceId`, `TransitionId`), so an arc between two places 
  cannot even be written down; `add_arc` also checks that both ends exist.
- `petri::Transition::label` is an `Option<String>`: `None` is a silent transition. 
  Labels are strings, not activity ids, so a model does not depend on the 
  dictionary of the log it was discovered from and can be checked against another 
  log.
- `petri::Place::name` is for presentation only; no algorithm relies on it.
- `petri::PetriNet::preset` and `postset` are •p and p•.
- `petri::Marking` maps places to token counts; `petri::AcceptingPetriNet` is the 
  net with its initial and final markings.
