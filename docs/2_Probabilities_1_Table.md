# Two Probabilities at One Table: Bayesian and Frequentist Perspectives on Poker and pkcore

Oct 8, 2026 · @Christoph

## Two questions, one deck

Poker asks two different probability questions in every hand, and each belongs to a different school. "How often does this hand win against that one?" is a frequentist question: the deck is a known, finite sampling frame, and the answer is a long-run frequency you can count. "What does my opponent hold, given what they just did?" is a Bayesian question: the cards are already dealt, nothing is random any more, and the only probability left is a degree of belief.

A strong player switches between the two without noticing. A poker library cannot be so casual, because each question needs its own data types. pkcore's layout shows the split: counting lives in the evaluator and the equity engine, belief lives in weighted ranges and opponent models, and the solver sits between them.

This essay reads the game and the library through both lenses, then lists where the code stops short of what either school would ask for. Source references are to pkcore 0.15.3 at commit `c44a3b2` (4 October 2026).

## The frequentist table

The frequentist view treats a hand as one draw from a repeatable experiment. Shuffle, deal, repeat forever; the probability of an event is the fraction of deals in which it happens. Poker suits this view unusually well, because the experiment is fully specified: 52 cards, uniform shuffle, fixed rules.

That makes most "odds" questions arithmetic, not inference. Aces against kings on a flop has 990 possible runouts, and you can score every one. The answer has no error bar, because nothing was estimated. pkcore's equity engine does exactly this when every seat's cards are known and the runout count is at most `exact_threshold` (default 100,000), and labels the result `Method::Exact`.

Inference enters only when the space is too big to count. Heads-up preflop has C(48,5) = 1,712,304 boards, and ranges or unknown seats multiply that further. The engine then switches to seeded Monte Carlo, and the answer becomes a sample statistic with a sampling distribution.

The doc comment on `max_samples` is the most frequentist passage in the codebase. It calls the default of 25,000 samples "a promise about precision", notes that error falls as 1/sqrt(n), and reports measured worst-case error over 40 seeds: about 0.7 percentage points. That matches theory. For an equity near 50%, the standard error at n = 25,000 is about 0.32 points, so a 95% interval is roughly ±0.6.

Two other frequentist ideas run through the library:

- **Expected value as a long-run average.** Pot odds, outs and EV (`analysis/pot_odds.rs`, `outs.rs`, `ev.rs`) only mean something over many repetitions. A single hand has an outcome, not an expectation.
- **Determinism as repeatability.** Every sampler takes a seed, and the kernel-purity work removed the last uninjectable source of randomness. The same seed replays the same experiment, which is what a frequentist claim needs in order to be checked.

The frequentist view runs out at the opponent. It can say how often a range beats your hand. It cannot say what the range is, because a specific opponent in a specific hand is not a repeatable draw from any known urn.

## The Bayesian table

The Bayesian view starts where the frequentist one stops: the opponent's cards are fixed but unknown, so probability describes your knowledge, not the deck. A range is a prior distribution over hole cards. Every action the opponent takes is evidence, and "putting someone on a hand" is Bayes' rule applied street by street.

```latex
P(\text{hand} \mid \text{action}) = \frac{P(\text{action} \mid \text{hand})\,P(\text{hand})}{\sum_{h} P(\text{action} \mid h)\,P(h)}
```

A worked case shows the mechanics. Suppose a villain's range is AA or AK: 6 combos of aces, 16 of ace-king. If they 4-bet aces always and ace-king a quarter of the time, the 4-bet leaves 6 weighted combos of aces against 4 of ace-king. Aces went from 27% of the range to 60%.

Three poker habits are Bayesian reasoning under other names:

- **Ranges are priors.** A position chart says what a reasonable player opens from the cutoff before you know anything about this player.
- **Strategies are likelihoods.** P(action | hand) is exactly what a strategy profile stores, which is why a solver's output doubles as an inference engine.
- **Blockers are conditioning.** Holding an ace and a king yourself cuts the villain's aces from 6 combos to 3 and ace-king from 16 to 9. Your own cards are data about theirs.

pkcore has the types for all three. `WeightedRange` and `WeightedCombos` hold a frequency per combo. `StrategyProfile` holds action frequencies per hand per node. `WeightedCombos::after_action` multiplies each combo's weight by the frequency of the observed action, which is the numerator of Bayes' rule.

The library even uses the vocabulary. A comment in `bot/range_model.rs` reads: "A position chart is a prior; an observed VPIP is evidence." What happens next in that function is less Bayesian than the sentence, and the last two sections return to it.

The Bayesian view has its own limit. A posterior is only as good as the likelihood model, and the model of how this opponent plays is the thing you least know. Assume the wrong strategy for the villain and Bayes' rule will update you confidently in the wrong direction.

## Where they meet: equilibrium and exploitation

The GTO-versus-exploitative argument in poker is the frequentist-versus-Bayesian argument in different clothes. Equilibrium play offers a worst-case guarantee that needs no belief about the opponent. Exploitative play maximises expected value against a belief about the opponent, and is exactly as good as that belief.

An equilibrium strategy is a minimax rule. It promises a floor on long-run winnings against every possible opponent, the way a confidence procedure promises coverage for every possible parameter value. CFR, which pkcore implements in vanilla, CFR+ and discounted variants, earns that guarantee the same way: regret bounds hold against any sequence of opponent play, with no prior anywhere in the proof.

Yet the inside of a solver is Bayesian machinery. Reach probabilities are unnormalised posteriors over hands given the action history. The value of an information set is an expectation over the opponent's hands, weighted by those posteriors. The solver assumes nothing about who the opponent is, and still does Bayes' rule at every node.

Decision theory makes the connection exact. In a zero-sum game, the minimax strategy is the best response to the least favourable opponent. Equilibrium is what a Bayesian plays when their prior over opponents is "the one who hurts me most". Exploitation is the same computation with a more optimistic, more informative prior.

This gives the two schools a clean division of labour at the table:

1. With no data on an opponent, play the equilibrium. It is the prior-free default.
2. As hands accumulate, shift toward the best response to what you have seen.
3. Bound the shift, because every step away from equilibrium is a bet that your read is right.

pkcore's bot layer follows this outline. `BotProfile::gto()` with the GTO playbook is the baseline. `bot/exploit.rs` adjusts that baseline from an opponent's observed statistics, and returns the profile untouched until sample-size gates are met. The gates are step 3 in crude form, and the further-exploration section proposes a smoother one.

## Cheat detection and benchmarking are inference problems

The two purposes the ecosystem is built for, catching cheats and ranking LLM agents, are both statistical inference, and each needs both schools. This section draws on the Sentinel spike and arena planning from earlier project work, which live outside the pkcore source read for this essay.

### Cheat detection

A detector is a hypothesis test. The null is honest play; the statistic is some fold over revealed hand records; the alarm fires when the statistic is too extreme. The frequentist framing fits an operator's needs: a false-positive rate is a policy you can state, audit and defend.

The spike's findings are textbook frequentist lessons. Stratifying by bet level removed false positives on adjacent honest seats, which is confounding control: without it, a pooled statistic mixes situations with different base rates. Soft-play collusion needing about twice the hands of a superuser leak is a statement about statistical power, since a subtler effect needs a larger sample.

The frequentist framing fails at the moment of accusation, where the base rate takes over. Suppose 1 player in 1,000 cheats and a detector catches 99% of cheats with a 1% false-positive rate. Among 100,000 players it flags 99 cheats and 999 honest players. A flagged player is a cheat with probability 9%.

That number is a posterior, and only Bayes' rule produces it. A defensible pipeline therefore reports in two currencies: an error rate for the procedure, and a likelihood ratio for the individual case that an adjudicator can combine with a prior.

### Benchmarking agents

Ranking agents by winnings is estimation under brutal variance. No-limit hold'em results commonly have a standard deviation near 80 to 100 big blinds per 100 hands (an approximate rule of thumb, not a pkcore measurement). At that noise level, separating two agents 5 bb/100 apart takes on the order of 100,000 hands.

Variance reduction attacks the noise instead of the sample size. Duplicate dealing replays the same cards with seats swapped, so card luck cancels. AIVAT subtracts a control variate built from known expected values of chance events. Both are frequentist devices that keep the estimator unbiased while shrinking its variance, and both depend on the deterministic, seeded replay the kernel already provides.

The Bayesian contribution is the ranking itself. A posterior over each agent's skill, in the manner of TrueSkill or a hierarchical win-rate model, answers "how likely is A better than B?" directly. A p-value answers a different question that arena spectators rarely mean to ask.

## Reading pkcore through both lenses

pkcore is strongest where the problem is counting and thinnest where it is belief: the frequentist machinery is finished and documented, while the Bayesian types exist but are mostly not yet wired into decisions. The observations below come from reading the source; nothing was compiled or run.

| Component | Path | Lens | What it commits to |
| --- | --- | --- | --- |
| Hand evaluation | `analysis/eval.rs`, `lookups/` | Neither | Deterministic ranking; no probability involved |
| Equity engine | `analysis/equity/` | Frequentist | Exact count when feasible, seeded sampling otherwise |
| Pot odds, outs, EV | `analysis/pot_odds.rs`, `outs.rs`, `ev.rs` | Frequentist | Long-run averages |
| CFR solver | `analysis/gto/solver.rs`, `regret.rs` | Minimax | Worst-case guarantee, measured by exploitability |
| Weighted ranges | `analysis/gto/weighted_combos.rs`, `bot/weighted_range.rs` | Bayesian | A distribution over holdings |
| Player statistics | `analysis/player_stats.rs` | Frequentist | Raw counts and ratios, three confidence bands |
| Villain range model | `bot/range_model.rs` | Bayesian in intent | Chart as prior, observed VPIP as evidence |
| Exploit rules | `bot/exploit.rs` | Threshold rules | Deviate when a ratio crosses a line |
| Exploit trainer | `bot/training/` | Frequentist | Evolution strategy on mean BB/100 |

Seven places where the two lenses show a gap:

1. **Sampled equity carries no uncertainty.** `EquityReport` returns `method` and `samples` but no standard error. The precision promise lives in a doc comment, so a caller cannot tell 48% from 52% apart from noise without redoing the arithmetic.
2. **Range seats are sampled one at a time.** `sample_once` picks each range seat uniformly, then rejects collisions only for later seats. With seat 1 on {AA, KK} and seat 2 on {AA}, seat 1 is dealt aces half the time. Counting compatible pairs gives 6 of 42, or 14%. The sampler under-applies card removal whenever ranges overlap.
3. **Weights are dropped before sampling.** `combos_from_weighted` keeps every non-zero entry at full weight because `PlayerSpec::Range` samples uniformly. The code documents this. A hand played 5% of the time counts the same as one played always.
4. **The prior is replaced, not updated.** `widen_by_reads` uses the position chart below 30 hands and the observed VPIP above it. At hand 30 the chart's information is discarded entirely. A posterior would blend the two in proportion to the evidence.
5. **Gates count hands, not opportunities.** `Confidence` and the `ExploitConfig` gates key on hands dealt. Thirty hands may hold three c-bet opportunities; folding to two of them reads as 67% and clears the 60% threshold.
6. **Villain ranges ignore the action history.** Every villain gets their position's `open_raise` range, callers included, because `TableSnapshot` carries no event log. The code flags this too. The likelihood half of Bayes' rule has no input.
7. **Exploitability looks clairvoyant.** `best_response_oop` and `best_response_ip` take both players' hands and pick the best child per matchup. A true best response must choose one action per information set, without seeing the opponent's cards. If that reading is right, the reported figure is an upper bound that stays above zero even at equilibrium.

`WeightedCombos::after_action` deserves a separate note. It is the Bayesian update the range model needs, but nothing else in `src` calls it. It also averages the action frequency across a combo's suits and rounds to whole percents, so repeated updates across streets will drift.

## Areas for further exploration

The highest-leverage work is on the Bayesian side, because the types are already there and the cheat-detection and arena goals both depend on calibrated belief. The directions below run from small and local to large and open.

### Finish the frequentist promises

1. **Put the error bar in the type.** Accumulate a sum of squares in `Tally` and add a standard error to `PlayerEquity` for sampled results. Then offer a precision target as an alternative to `max_samples`: sample until the interval is narrower than the caller asked for.
2. **Sample deals jointly.** Reject and redraw the whole deal on any collision, so the result is uniform over compatible assignments. Exact enumeration over small overlapping ranges gives a ground truth to test against, which makes this a natural testkit fixture.
3. **Honour weights in the sampler.** A weighted `PlayerSpec` variant would let mixed-strategy ranges reach the equity engine intact. This is the precondition for every Bayesian item below.
4. **Check exploitability against a known answer.** Kuhn poker has a known equilibrium and game value of −1/18 for the first player. A best response computed per information set should report zero there; the current per-matchup traversal can be tested the same way.
5. **Give simulations a variance.** `SimResult` reports net chips only. Per-hand results would allow an interval on BB/100, and duplicate dealing inside `SimTable` would shrink it. The exploit trainer selects on mean BB/100, so it inherits whatever noise the evaluator has.

### Make the belief machinery real

6. **Replace thresholds with posteriors.** Model each ratio statistic as a Beta distribution whose prior comes from the chart or the player population. The estimate then moves smoothly from prior to data, per opportunity instead of per hand, and the three `Confidence` bands become a credible interval.

   ```latex
   \hat{p} = \frac{\alpha + k}{\alpha + \beta + n}
   ```

   Here k is successes in n opportunities, and α + β is the prior's weight in pseudo-observations. `PlayerStats` already keeps per-position counters, so a hierarchy of population, player and position is within reach.
7. **Track ranges through the hand.** Carry the action history into the decider's view, then apply `after_action` per hand with floating-point weights on each villain action. This turns the comment "a chart is a prior" into running code.
8. **Scale exploitation by confidence.** The fixed multipliers in `ExploitConfig` could become functions of posterior width. Thompson sampling, which draws an opponent model from the posterior and best-responds to the draw, is the simplest principled version. Restricted Nash response bounds the downside.

### Open questions for the ecosystem

9. **Detectors that report likelihood ratios.** The `CheatTexture` generators supply labelled data for the alternative hypothesis, which is exactly what a likelihood ratio needs. Sequential tests in the manner of Wald's SPRT would let a detector decide as soon as evidence suffices. With many seat pairs under test, false discovery control matters as much as any single threshold.
10. **Benchmark belief, not only action.** PokerBench scores an agent's action against a solver label, and its `ev_loss` field is still unfilled. A complementary test asks the agent for the villain's range and scores it against the kernel's computed posterior with a proper scoring rule. That measures whether an LLM reasons like a Bayesian, separately from whether it plays well.
11. **Tilt as change-point detection.** The Cats Playing Poker idea of measuring behaviour under pressure is a question of when a player's strategy changed. Bayesian online change-point methods give that a formal shape.
12. **Priors as data, not code.** Kernel purity suggests a rule: posteriors are pure folds over events, and priors are injected values like seeds. That keeps belief replayable and auditable, which evidence in a cheating case requires.
13. **Proving the frequentist premise.** Every frequency in this essay assumes a uniform shuffle. Mental-poker protocols turn that assumption into something each player can verify, which is the one place cryptography and statistics meet in this ecosystem.

## What each view is for

Neither school wins at poker; each owns a different object. Frequencies belong to the deck and to procedures: equity, error rates, win rates, the guarantees of an equilibrium. Beliefs belong to opponents and to single cases: this villain's range, this flagged account, this agent's skill.

A kernel built on determinism and replay is frequentist by temperament, and pkcore's counting is the better for it. The cheat-detection purpose pulls the other way, since an accusation is a claim about one case. The library's next step is to make belief as replayable as the shuffle already is.

## Resources for further study

Start with Neller and Lanctot for the solver, Southey et al. for Bayesian opponent modelling, and Burch et al. for variance reduction; those three map most directly onto the exploration items above. Every linked page was opened on 8 October 2026. The two unlinked entries are cited from memory because their publisher pages could not be opened.

### The two schools of statistics

| Resource | Why read it | Relates to |
| --- | --- | --- |
| [Computer Age Statistical Inference](https://hastie.su.domains/CASI/), Efron and Hastie (2016) | Treats frequentist, Bayesian and Fisherian inference side by side, with their trade-offs | The essay's framing |
| [Bayesian Data Analysis, 3rd edition](https://sites.stat.columbia.edu/gelman/book/), Gelman et al. | The standard text on priors, hierarchical models and posterior checking; free PDF for non-commercial use | Items 6 and 8 |
| [Monte Carlo theory, methods and examples](https://artowen.su.domains/mc/), Art Owen | Draft book online; chapters 8 to 10 cover variance reduction and importance sampling | Items 1, 2 and 5 |
| Sequential Tests of Statistical Hypotheses, Abraham Wald, Annals of Mathematical Statistics (1945) | The original sequential probability ratio test | Item 9 |

### Equilibrium and solving

| Resource | Why read it | Relates to |
| --- | --- | --- |
| [An Introduction to Counterfactual Regret Minimization](https://modelai.gettysburg.edu/2013/cfr/index.html), Neller and Lanctot | Tutorial with code and exercises, including a Kuhn poker trainer | Item 4 |
| [Regret Minimization in Games with Incomplete Information](https://proceedings.neurips.cc/paper/2007/hash/08d98638c6fcd194a4b1e6992063e944-Abstract.html), Zinkevich et al. (2007) | The paper that introduced CFR | The solver |
| [Solving Large Imperfect Information Games Using CFR+](https://arxiv.org/abs/1407.5042), Tammelin (2014) | Source of the regret floor and linear averaging in pkcore's `CfrPlus` variant | The solver |
| [Solving Imperfect-Information Games via Discounted Regret Minimization](https://arxiv.org/abs/1809.04040), Brown and Sandholm (2018) | Source of the `Discounted` variant | The solver |
| [Accelerating Best Response Calculation in Large Extensive Games](https://ijcai.org/Abstract/11/054), Johanson et al. (2011) | How to compute a true best response per information set, efficiently | Item 4 and gap 7 |
| [Heads-up Limit Hold'em Poker is Solved](https://bowlingmh.github.io/publications/b2hd-15science.html), Bowling et al., Science (2015) | What "solved" means statistically: exploitability too small to detect in a lifetime of play | Equilibrium as a guarantee |
| The Mathematics of Poker, Chen and Ankenman (ConJelCo, 2006) | Poker-first treatment of equity, ranges and optimal play | Background |

### Belief, exploitation and evaluation

| Resource | Why read it | Relates to |
| --- | --- | --- |
| [Bayes' Bluff: Opponent Modelling in Poker](https://arxiv.org/abs/1207.1411), Southey et al. | Posterior over opponent strategies, with Bayesian best response and Thompson-style responses | Items 6 to 8 |
| [Bayesian Opponent Exploitation in Imperfect-Information Games](https://arxiv.org/abs/1603.03491), Ganzfried and Sun (2016) | Exact best response to an opponent modelled with a Dirichlet prior | Item 8 |
| [Computing Robust Counter-Strategies](https://proceedings.neurips.cc/paper/2007/hash/6e7b33fdea3adc80ebd648fffb665bb8-Abstract.html), Johanson, Zinkevich and Bowling (2007) | Restricted Nash response: exploit a model while bounding the loss if it is wrong | Item 8 |
| [A Tutorial on Thompson Sampling](https://arxiv.org/abs/1707.02038), Russo et al. (2017) | Acting on posterior draws instead of point estimates | Item 8 |
| [AIVAT: A New Variance Reduction Technique for Agent Evaluation in Imperfect Information Games](https://arxiv.org/abs/1612.06915), Burch et al. (2016) | Unbiased control variates for poker win rates | Item 5 and arena ranking |
| [TrueSkill: A Bayesian Skill Rating System](https://www.microsoft.com/en-us/research/publication/trueskilltm-a-bayesian-skill-rating-system/), Herbrich, Minka and Graepel (2007) | Skill as a posterior, updated per game | Arena ranking |
| [PokerBench: Training Large Language Models to become Professional Poker Players](https://arxiv.org/abs/2501.08328), Zhuang et al. (2025) | The benchmark behind pkcore's `pokerbench` module | Item 10 |
| [Bayesian Online Changepoint Detection](https://arxiv.org/abs/0710.3742), Adams and MacKay (2007) | Online posterior over when a process changed | Item 11 |
