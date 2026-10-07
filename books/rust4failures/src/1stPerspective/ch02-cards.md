# Cards

The game is No Limit Texas Hold'em. What makes games like poker particularly interesting is that, unlike games like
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

You start with a deck of 52 playing cards.

```txt
A♠ K♠ Q♠ J♠ T♠ 9♠ 8♠ 7♠ 6♠ 5♠ 4♠ 3♠ 2♠
A♥ K♥ Q♥ J♥ T♥ 9♥ 8♥ 7♥ 6♥ 5♥ 4♥ 3♥ 2♥
A♦ K♦ Q♦ J♦ T♦ 9♦ 8♦ 7♦ 6♦ 5♦ 4♦ 3♦ 2♦
A♣ K♣ Q♣ J♣ T♣ 9♣ 8♣ 7♣ 6♣ 5♣ 4♣ 3♣ 2♣
```