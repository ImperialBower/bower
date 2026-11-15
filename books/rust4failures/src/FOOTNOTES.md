# Footnotes

### <a id="fn-1"></a>1

It's a bit clunky, but it works. I am forever grateful that I don't have to wire in some
third party application to get decent linting off of a project, and because they are done by the
Rust language team themselves, they are extra solid.

[↩](1stPerspective/ch01-local_development.md#fnref-1)

### <a id="fn-2"></a>2

The Rust book has a [whole chapter on doing this](https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html), and I may be a fool for trying to do it myself .

[↩](1stPerspective/ch01a-scratch.md#fnref-2)

### <a id="fn-3"></a>3

All unit tests are self fulfilling prophecies. As a
developer, you need to conceive it to write it. The thing is, visualizing things is something
that can be rather challenging. We have so many built in preconceived notions, and
compound on top of the fact that the human brain can be very bad at picturing things it has
never seen before. This is why I always have a command line perspective on my core libraries.

[↩](1stPerspective/ch01a-scratch.md#fnref-3)

### <a id="fn-4"></a>4

A few things that I should call out:

**This is a main method**, which doesn't exist in Rust libraries, which is why it's in the examples folder. This is
where you can throw some toy programs to test out your work. I find it an essential part of the work I do, and love
the fact that I don't have to set up a whole other repo to test out my code.

**Line 6.** Yes, its an empty line. 44 years ago I was coding in the Kennedy High Computer Science lab (go Eagles 🦅)
when I suddenly got hit with this crippling migraine. My teachers thought I was having a drug overdose, this being
the height of the crack cocaine era, and I was quickly put in an ambulance and taken to a hospital to get a CT Scan.
Turns out, it was a good ol' fashioned migraine headache... one of many I would get over the years as a side effect of
the unnatural act of staring at computers all day. Over the years I've gotten pretty good at telling that one is setting in, but the wondeful sparkling pixies that start
to dance around on the edges of my eyes, them telling me to stop working and take a break.

One of the big ways that I have found to relieve this is to to write my code in a way that it breathes. Structure the
sections of methods so that I can easily tell where's the setup, and where's the programatic punchline. I have become
obsessed with making code easy to scan. I will spend hours cleaning up codebases when I join projects if they are the
textual equivalent of [Phil Spector's Wall of Sound](https://en.wikipedia.org/wiki/Wall_of_Sound).

Later one we'll discover how important I find this for unit tests, where the spacing makes in significantly easier
to tell what the test is trying to accomplish by separating the code out betweem set, the action were are testing, and
the validations that the thing did what it was supposed to do. 

The bottom line for all this is **I don't want to have to think if I don't need to.**

[↩](1stPerspective/ch01a-scratch.md#fnref-4)

### <a id="fn-5"></a>5

**One important thing to call out** is
that we wouldn't be doing that in our actual library. This is just an example program that will be included in the repository.
Normally, we would be including this as a part of another executable program as a dependency.

[↩](1stPerspective/ch01a-scratch.md#fnref-5)

### <a id="fn-6"></a>6

IDK why I am always using militaristic references when I talk about code. Clearly it's some sort of trauma
response to feelings of inferiority I had as a child, but there you have it. And let's be real... Batman was a
significant part of the problem. His families hording of wealth, and exploitation of the masses of Gotham City
is a bit reason why there was so much crime in the city in the first place. Rather than seeing that his trauma was fueled
by the very greed his family lived by, he decided to double down on their dark path of militaristic expansion, and
exploitation creating a toxic cycle of exploitation. The fact that he personally profited by the people criminals
he put in Arkham Asylum is a clear sign of just how broken he was as a person. Superman had nothing to gain from his
actions but a personal feeling of satisfaction. Bruce Wayne, however, was a bottomless pit of unfulfillable need
that stands as the warning symbol of our times.

[↩](1stPerspective/ch01a-scratch.md#fnref-6)

### <a id="fn-7"></a>7

One of my favorite programming books is [Joshua Bloch's Effective Java](https://www.oreilly.com/library/view/effective-java-3rd/9780134686097/)
The frankness with which he goes over the mistakes they made early on when developing libraries for the language had a
profound effect on me.

[↩](1stPerspective/ch01a-scratch.md#fnref-7)

### <a id="fn-8"></a>8

Yes, I was one of those assholes that read the Monster Manual and the D&D Dungeon
Master's Guide even though I was just a player.

[↩](1stPerspective/ch01a-scratch.md#fnref-8)

### <a id="fn-9"></a>9

Here are the classics:

- [The Rust Programming Language](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Comprehensive Rust 🦀](https://google.github.io/comprehensive-rust/)
- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/)
- [The Rust Reference](https://doc.rust-lang.org/reference/)

[↩](1stPerspective/ch01a-scratch.md#fnref-9)

### <a id="fn-10"></a>10

As someone who got their start coding in Perl, PHP and Java, it took me a long time to get used to immutable variables.
It felt like a needless pain in the ass. Over time I started to realize that this `pain in the ass` eliminated a lot of
hard to debug problems.

The big thing I've learned to love in Rust is that it forces you to consiously do what you want the program to do. There
is much less secret, under the hood magic like JavaScript or Ruby. 

[↩](1stPerspective/ch01a-scratch.md#fnref-10)

### <a id="fn-11"></a>11

One the the best programmers blew my mind by how he would code something and then just delete it. >> NAME PERMISSION ? <<
For some reason I have always felt like my code was precious. The idea of spending hours on something and then just
deleting it seemed like a crime. However, what he was doing was just priming his mind for how he was going to solve
the specific task at hand and then starting over now that he had it in his head.

There was a reason his code was so good... it was always focused on the objective.

[↩](1stPerspective/ch01a-scratch.md#fnref-11)

### <a id="fn-12"></a>12

- [The Mathematics Of Playing Cards.](https://niobelive.medium.com/the-mathematics-of-playing-cards-72807aa9656d)
- [Is a Deck of Cards Secretly a Calendar? The Math Works. The History Doesn't](https://klondikesolitaire.com/blog/is-a-deck-of-cards-a-calendar/)

[↩](1stPerspective/ch02-cards.md#fnref-12)

### <a id="fn-13"></a>13

An Elon is the wealth of the current world's richest man, Elon Musk as 
[measured](https://www.forbes.com/real-time-billionaires/) at the time of writing. 

[↩](1stPerspective/ch02-cards.md#fnref-13)

### <a id="fn-14"></a>14

We will care about the order of the cards later on when we deal with sorting how the cards are displayed later on.

[↩](1stPerspective/ch02-cards.md#fnref-14)

### <a id="fn-15"></a>15

One thing that I was surprised to learn about when researching this section was that there's beef in mathematics
circles about how this is notated. 



$$
{}_nC_r = \frac{n!}{(n-r)!} \cdot \frac{1}{r!}
$$

$$
\begin{aligned}
{}_{52}C_5 &= \frac{52!}{(52-5)!} \cdot \frac{1}{5!} \\
&= \frac{52 \cdot 51 \cdot 50 \cdot 49 \cdot 48}{1} \cdot \frac{1}{120} \\
&= \text{311,875,200} \cdot \frac{1}{120} \\
&= \text{2,598,960}
\end{aligned}
$$

$$
{}_{52}C_5 = \binom{52}{5} = \frac{52!}{5!\,(52-5)!}
= \frac{52 \cdot 51 \cdot 50 \cdot 49 \cdot 48}{5 \cdot 4 \cdot 3 \cdot 2 \cdot 1}
= \text{2,598,960}
$$


In French notation, your formula ${}_nC_r = \frac{n!}{(n-r)!} \cdot \frac{1}{r!}$ becomes:

$$
C_n^p = \frac{A_n^p}{p!} = \frac{n!}{p!\,(n-p)!}
$$

French notation has a separate symbol for the first factor, $\frac{n!}{(n-p)!}$. That's $A_n^p$, the arrangements: the number of ordered ways to draw p items from n. A combination is an arrangement divided by the p! orderings, so your two-factor formula splits naturally into two steps.

With the numbers for a 5-card hand:

$$
\begin{aligned}
A_{52}^{5} &= \frac{52!}{(52-5)!} = 52 \times 51 \times 50 \times 49 \times 48 = \text{311 875 200} \\
C_{52}^{5} &= \frac{A_{52}^{5}}{5!} = \fraext{2 598 960}
\end{aligned}
$$



13 ranks, 4 suits,
all easily stored and shuffled and thrown.

[↩](1stPerspective/ch02-cards.md#fnref-15)

### <a id="fn-16"></a>16

At first I thought that I would try to organize this, weaving in theory into the code as we code together, demonstrating
a planned, rational journey together. I find it extremely inspiring how developers can plan out what they want to
accomplish with clear design documents for
[games](https://gamedevbeginner.com/how-to-write-a-game-design-document-with-examples/) or
[complex systems](https://dzone.com/articles/guide-to-write-a-system-design-document), and I've certainly written
many of the latter in a professional capacity, except that's not how I approached the work that is the foundation of
this book, and it's not how I want to write about it.

I guess the formal definition of the area of exploration is called
[Domain-driven design](https://en.wikipedia.org/wiki/Domain-driven_design), a term coined by Eric Evans in 2003 in a
book by the same name. The concepts in that book had a profound effect on me when I was evolving into a reckless startup
developer to a consultant for various companies.

But there are aspects of DDD that I will not be including. This is not a book about stake holders, or creating a
[Ubiquitous Language](https://martinfowler.com/bliki/UbiquitousLanguage.html) for our
[Bounded Contexts](https://martinfowler.com/bliki/BoundedContext.html). At least not yet... perhaps never.

It's strange... you'd think that as much money I've made for for so many people that I'd value their
opinion more about these things, but the truth is, I don't. For me, the domain of a system is not the same thing as the
utility of said domain. A well designed domain should be able to flower into an almost unlimited number of possible
applications and perspectives. Stakeholders are thirsty, and thirsty, starving people aren't particularly creative.
They want their value NOW. They don't care about quality. They could give a flying fuck about flexibility. They just
had to sell their souls to a room full of sociopathic investors, and need to hit that sweet sweet startup lottery, baby!

They're junkies. Gambling junkies. And man, now that they're sniffing that A.I. crack, it's like 1983 all over again.

It's only recently that I realized it. I should have noticed sooner, growning up around musicians duing the final days
of the world [Freeway Ricky Ross](https://en.wikipedia.org/wiki/Freeway_Ricky_Ross) built. (Trust me, metal heads and
gangsta rappers got nothing on orchestral brass players. Don't let the Ravel fool ya.)

Having said that, I love you guys. Hey, late stage Capitalism is a hell of a drug. But I'm not getting high off my own
supply. Let me cook. And when we cook, our muse is [Telos](../prelude/ch00_-telos.md). This is problem spelunking.
Exploring a concept, and discovering how it realizes in digital form. It uses lenses of perspective,
to give us windows into these ideas, and see how they manifest into practical tools and utilities. It's a journey, not
a destination.

I started this because I like watching poker shows, and I was curious about all the statistics and graphics that they
show, and about the poker solvers that they talk about. I wanted to take the game, and try to distill it down to
it's essence, and then see how the types that make it up can be shaped into more complex things.

[↩](1stPerspective/ch02-cards.md#fnref-16)
