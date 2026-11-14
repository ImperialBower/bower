# Cards

## Permutations

One of the purist examples of [Telos](../prelude/ch00_-telos.md) is the standard deck of playing cards. It is simplicity itself. Yet, that simplicity
hosts many dimensions and perspectives.<sup id="fnref-11">[11](../FOOTNOTES.md#fn-11)</sup> The most interesting is how
it so easily intersects into math.

When you shuffle a deck of cards, there are [52!](https://en.wikipedia.org/wiki/Factorial), o possible permutations of
shuffles of the deck. Put another way...

$$
\begin{aligned}
52! = {} & 52 \times 51 \times 50 \times 49 \times 48 \times 47 \times 46 \times 45 \times 44 \times 43 \times 42 \times 41 \times 40 \\
\times {} & 39 \times 38 \times 37 \times 36 \times 35 \times 34 \times 33 \times 32 \times 31 \times 30 \times 29 \times 28 \times 27 \\
\times {} & 26 \times 25 \times 24 \times 23 \times 22 \times 21 \times 20 \times 19 \times 18 \times 17 \times 16 \times 15 \times 14 \\
\times {} & 13 \times 12 \times 11 \times 10 \times 9 \times 8 \times 7 \times 6 \times 5 \times 4 \times 3 \times 2 \times 1
\end{aligned}
$$
    
That's 80 unvigintillion, 658 vigintillion, 175 novemdecillion, 170 octodecillion, 943 septendecillion, 878 sexdecillion,
571 quindecillion, 660 quattuordecillion, 636 tredecillion, 856 duodecillion, 403 undecillion, 766 decillion, 
975 nonillion, 289 octillion, 505 septillion, 440 sextillion, 883 quintillion, 277 quadrillion, 824 trillion different
possible shuffles. That's the equivalent of 92,924,164,943,483,731,073,341,747,530,419,088,680,881,141,123,138,046,082
or 92.9 septendecillion Elons!<sup id="fnref-12">[12](../FOOTNOTES.md#fn-12)</sup> That's [alot](https://czep.net/weblog/52cards.html).

## Combinations

A primary tool in how these permutations become manageable enough to play games with is [combinatorics](https://en.wikipedia.org/wiki/Combinatorics).
This manageable, quantifiable breakdown of seeming randomness is why playing cards are so often exployed as
contextual tools in such fields as [probability theory](https://en.wikipedia.org/wiki/Probability_theory),
[discrete mathematics](https://en.wikipedia.org/wiki/Discrete_mathematics), and [game theory](https://en.wikipedia.org/wiki/Game_theory).

**WARNING: I am not a mathematician; a failing that will become more and more pronounced as we continue on with this journey.** 

The particular game we are focused on is Poker. There are many variations of the game, but they all start with the basic 
concept of each player having a hand made up of five cards. That doesn't matter if you're talking about 
[5 Card Draw](https://en.wikipedia.org/wiki/Five-card_draw),
[Stud](https://en.wikipedia.org/wiki/Stud_poker), [Omaha 8 or Better](https://en.wikipedia.org/wiki/Omaha_hold_%27em#Omaha_hi-low_split-8_or_better), 
[Razz](https://en.wikipedia.org/wiki/Razz_(poker)), [Texas Hold'em](https://en.wikipedia.org/wiki/Texas_hold_%27em), or
[Chicago](https://en.wikipedia.org/wiki/Chicago_(poker_card_game)).

Since the order of the cards doesn't matter in terms of the values of the individual hands, when it comes to determining
the different possible hands that a player can have, we only care about the possible combinations.<sup id="fnref-13">[13](../FOOTNOTES.md#fn-13)</sup>

The math nerds 🤓 would notate this as: <sup id="fnref-14">[14](../FOOTNOTES.md#fn-14)</sup>

$$
{}_{52}C_5 = \binom{52}{5} = \frac{52!}{5!\,(52-5)!}
= \frac{52 \cdot 51 \cdot 50 \cdot 49 \cdot 48}{5 \cdot 4 \cdot 3 \cdot 2 \cdot 1}
= \text{2,598,960}
$$

The game is No Limit Texas Hold'em, specifically an exploration of playing cards, and how they can be digitally
programmed to reflect the different perspectives that games of poker can have.<sup id="fnref-15">[15](../FOOTNOTES.md#fn-15)</sup>



A 52 card deck is a wonder


-------
-------

What makes games like poker particularly interesting is that, unlike games like
chess, players only have access to a subset of the total information that makes up the game at any point in time. 

In Chess, everything you know about the state of the game is right there in front of you:

```txt
      a   b   c   d   e   f   g   h
    +---+---+---+---+---+---+---+---+
  8 | ♜ | ♞ | ♝ | ♛ | ♚ | ♝ | ♞ | ♜ | 8
    +---+---+---+---+---+---+---+---+
  7 | ♟ | ♟ | ♟ | ♟ | ♟ | ♟ | ♟ | ♟ | 7
    +---+---+---+---+---+---+---+---+
  6 |   |   |   |   |   |   |   |   | 6
    +---+---+---+---+---+---+---+---+
  5 |   |   |   |   |   |   |   |   | 5
    +---+---+---+---+---+---+---+---+
  4 |   |   |   |   |   |   |   |   | 4
    +---+---+---+---+---+---+---+---+
  3 |   |   |   |   |   |   |   |   | 3
    +---+---+---+---+---+---+---+---+
  2 | ♙ | ♙ | ♙ | ♙ | ♙ | ♙ | ♙ | ♙ | 2
    +---+---+---+---+---+---+---+---+
  1 | ♖ | ♘ | ♗ | ♕ | ♔ | ♗ | ♘ | ♖ | 1
    +---+---+---+---+---+---+---+---+
      a   b   c   d   e   f   g   h
```

What makes it a challenge, is how quickly the different possibilities can spiral out of human comprehension. The 
mathmetician Claude Shannon, OG computer chess programmer, described what is now called the
[Shannon Number](https://en.wikipedia.org/wiki/Shannon_number), 10¹²⁰, which is 
a conservative lower bound of the game-tree complexity of chess. Now I am not a mathmetician, but that's a lot. Chess
becomes a pure force of calculation on the part of the players, which of course creates nothing but [very stable
geniuses](https://www.chess.com/blog/Rinckens/the-border-between-genius-and-craziness-is-only-a-thin-line). 

Poker, on the other hand, is a game where you only know what you can see, what you can sense, and what you can remember.
What Game Theory calls, a [game of incomplete information](https://en.wikipedia.org/wiki/Bayesian_game). 

Now, I'm not telling you this because I want to flex on how smart I am. I'm telling you this as a hint to how stupid I 
am, and how as we go down this path, me and my big brain are going to do a lot of very time consuming shit, that would
have been better spent cracking open a book, or talking to an expert. But what's the fun in that? Lord knows us comp
sci guys are the masters of time and space and have already taken over the world, so why should we bother listening
to anyone else?

You start with a deck of 52 [playing cards](https://www.youtube.com/watch?v=kY6DmPs4klU).

```txt
A♠ K♠ Q♠ J♠ T♠ 9♠ 8♠ 7♠ 6♠ 5♠ 4♠ 3♠ 2♠
A♥ K♥ Q♥ J♥ T♥ 9♥ 8♥ 7♥ 6♥ 5♥ 4♥ 3♥ 2♥
A♦ K♦ Q♦ J♦ T♦ 9♦ 8♦ 7♦ 6♦ 5♦ 4♦ 3♦ 2♦
A♣ K♣ Q♣ J♣ T♣ 9♣ 8♣ 7♣ 6♣ 5♣ 4♣ 3♣ 2♣
```

There is not a more concentrated form of pure mischief than the deck of cards. Much like pasta, 
playing cards started in [ancient China](https://en.wikipedia.org/wiki/Chinese_playing_cards) as 
a drinking game before spreading through [India](https://en.wikipedia.org/wiki/Ganjifa),
[Persia](https://en.wikipedia.org/wiki/As-Nas) and Egypt, only to arrive in Europe in the late 14th century; 
the first record of which was their being banned in the city of Bern in 1367. 

The modern deck that we play today in casinos is what is called the
[French Deck](https://en.wikipedia.org/wiki/French-suited_playing_cards) because of their
choice of suits being Spades, Hearts, Diamonds and Clubs, as well as their introduction of 
the Queen. _🇫🇷 Vive la France! 🇫🇷_

## Deconstructing the Cards

In our quest to bring poker into The Matrix, we need to define what they are digitally. 

If we were to define cards from a [DDD](https://en.wikipedia.org/wiki/Domain-driven_design#Building_blocks)
perspective we would call them [Value Objects](https://en.wikipedia.org/wiki/Value_object). But
we would also call their Ranks and Suits Value Objects, as well as their collection into a Deck or 52, 
or the hands each players are dealt, or the common cards sitting in the middle of the table. One of the funny things
about talking with computer scientists is, given how specific their craft is, it sure can be fucking vague. 

The truth is, that every domain you wrestle with has its own unique set of textures. In finance, it is the hell that 
is decimal places and percentages. In mail, it's the nightmare that is addresses and zip codes. 

Playing cards are a fun one. I can't think of any domain where the underlying structures are so simple, and yet the 
results can be so complex. Maybe it's just that mathmeticians are all degenerate gamblers, but they've managed to make
a simple deck of 52 cards a central player in the study in the fields of [combinatorics](https://en.wikipedia.org/wiki/Combinatorics),
[probability](https://en.wikipedia.org/wiki/Probability), [information](https://en.wikipedia.org/wiki/Information_theory),
[game](https://en.wikipedia.org/wiki/Game_theory) and [group](https://en.wikipedia.org/wiki/Group_theory) theory, as well
as the study of the surprisingly tricky and soon to be very much in the news thanks to the fun that is quantum computing:
[randomness](https://en.wikipedia.org/wiki/Randomness).



