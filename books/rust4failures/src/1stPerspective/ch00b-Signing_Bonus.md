## Signing Bonus

*"So, what are you working on?"*

*It was my first day working on an engagement for a major clothing retailer. The question came from the gentleman sitting next to me on the open floor of their stunning corporate main office. "Nothing. I don't access yet."*

*He laughed. "Oh, your signing bonus."*

*"My what?"*

*"Your signing bonus. Getting paid to do nothing... that's your signing bonus. Here it's around two weeks."*

The [U.S. Bureau of Labor Statistics](https://www.bls.gov/) and
[Lightcast](https://kb.lightcast.io/en/articles/7932528-bureau-of-labor-statistics-bls) estimated that the replacement
rate of tech workers in the United States from 2024-2034 is going to average around 350,000 workers annually.

If there are 350,000 workers making a median annual salary of around $100,000, and they are unable to do any meaningful
work for two weeks at $3,846.16 per worker, that translates to $1,346,156,000 a year.

Now I'm betting that a lot of you are surprised at the figure of two weeks. In my experience, two weeks is pretty
normal. Worst case scenario I've experienced was three months and then having the project cancelled before any real
work could be done.

But wait, there's more! This is just the cost in terms of the developer. The fact is that you can have dozens of people
working to try to get them access, and others checking in on the status of their access. This often leads to what I call
the **smartest/stupidest anti-pattern**: that's where you have the smartest, most talented people on your team the solving
the stupidest problems.

> **Smartest/stupidest Anti-pattern**
> 
> _Where you have the smartest people solving the stupidest problems._

A lot of times this anti-pattern can be masked as gatekeeping. The great 10x developer that doesn't trust anyone else
to mess with querying the internals of your no-sql database. Rube-Goldberg like deployment rituals that can only be
run by those have done the ritual sacrifices to join Eternal Order of the Neovingians. 

## Xoom

I'm sure I am cursed with noticing how bad things are by how good they were for my first startup. It was my first day
working for my first startup: [Xoom.com](https://rip.so/xoom.html). (You can see a variation of how it looked like
on the Wayback Machine's archive of [Xoom.it](https://web.archive.org/web/20000511030104/http://xoom.it/).)

I was escorted over the the main front-end developer for the site: [Jeff Glover](https://jeffglover.com/). Jeff showed
me my cubicle, and then said, "let's get you setup." We walked to a small computer retailer, where he ordered a Mac Pro,
and a large monitor, plopping down the corpo credit card. It was delivered that afternoon. Back at the office, he handed
me a zip drive with all the software I would need, and we were off to the races. 

Since then I've seen onboarding times that have run from the median of 2 weeks to as much as 6 months. In a way, this
is the inverse of the [doorman fallacy](https://en.wikipedia.org/wiki/Doorman_fallacy). Instead of being completely
ignorant of all the wonderful things that someone in a particular role does, it's complete ignorance of all the 
gatekeepers and bureaucracy that keeps people from doing their jobs. This is generally because, most companies are
focused on their spreadsheets full of $$$, with little visiblity of the friction under the surface of those numbers. 

## Reibung

One of my favorite authors on the craft of software development is
[Carl von Clausewitz](https://en.wikipedia.org/wiki/Carl_von_Clausewitz). His groundbreaking work on software
engineering, [Vom Kriege (On War)](https://en.wikipedia.org/wiki/On_War), while a seminal work within the area of 
military studies, has not, IMHO, received it's proper attention within the are of software. 

> ASIDE: _This is a classic example of my favorite type of joke: one that only I get. If you do get them, give yourself
> 🔟 points! _

von Clausewitz is most famous for his statement: "_Der Krieg ist eine bloße Fortsetzung der Politik mit anderen Mitteln,_"
or _War is simply the continuation of politics by other means._ I would like to add a continuation of this statement:

> **On Software**
> 
> _War is simply the continuation of politics by other means._
> _Software is simply the continuation of war by other means._

As we see companies compete to see who can create the best synthesis of Orwell's **1984**, Neal Stephenson's
**Snow Crash** (footnote: if you haven't read Snow Crash, do so and then look at demo video's from
[Boston Dynamics](https://en.wikipedia.org/wiki/Boston_Dynamics)),
and the Bible's **Book of Revelations**, .

The big idea of von Clausewitz is reibung, or friction. It is the embodiment of what I coined as the 
inverse doorman fallacy. Let's walk through some of the dimensions of friction, and map them to the wonderful world
of software development, shall we 😁? 

> **ASIDE:** When I was researching this section of the book, I stumbled across a title that clearly indicated we are
> on similar pages: _Carl von Clausewitz, the Fog-of-War, and the AI Revolution: The Real World Is Not A Game Of Go_, 
> by [Rodrick Wallace](https://www.goodreads.com/author/show/262949.Rodrick_Wallace).
> 
> This guy is clearly 10x smarter and more edamacated than me, but I want to get these ideas out of my head before I
> checkout his book, which, between the title and the copyright date of 2018, was way ahead of the curve.  
> 
> Now, as an caveat, I do have the advantage if living in the middle of the dystopian hellscape that is the our current
> Nerd Reich Utopia.

### Physical Exhaustion & Danger

> "_Der Krieg ist das Gebiet körperlicher Anstrengungen und Leiden; um dadurch nicht zugrunde gerichtet zu werden, bedarf es einer gewissen Kraft des Körpers und der Seele, die, angeboren oder eingeübt, gleichgültig dagegen macht._"
> 
> "_War is the realm of physical exertion and suffering. These will destroy us unless we can make ourselves indifferent to them, and for this birth or training must provide us with a certain strength of body and soul._"
> 
> On War - Book 1, Chapter 3

While it is logical to presume this when actual war is happening, this is more a trait of the toxic culture pf modern
software developent forged in the Silicon Valley startup culture were I got my beginning. One example I experience was
from a startup trying to create an authication agregator that would quickly be wiped off the map when companies such
as Google and Apple created their own solutions baked into their prducts. We were told that if we didn't work a minimum
of 60 hours a week, we weren't team players. I warn people about this because I consider falling for it one of the 
biggest mistakes of my life, since it caused me to miss a significant portion time of my son growing up. 

Now, you can see it through the Pantheon of Stupid™ with examples such as:

- [Dara Khosrowshahi](https://en.wikipedia.org/wiki/Dara_Khosrowshahi), CEO of Uber, who [expects his employees to work on the weekends](https://fortune.com/article/uber-ceo-dara-khosrowshahi-really-demanding-work-culture-includes-expecting-employees-answer-emails-over-weekend-dont-come-here-if-you-want-to-coast/).
- [Daksh Gupta](https://dakshgupta.com/), CEO of the AI code review startup Greptile, expects employees to work [84 hours a week](https://www.nbcbayarea.com/news/local/greptile-daksh-gupta-84-hour-work-week/3725977/).
- [Niraj Shah](https://en.wikipedia.org/wiki/Niraj_Shah), CEO of Wayfair, who [said](https://www.entrepreneur.com/business-news/ceo-under-fire-for-saying-employees-need-to-work-more/467423), "_Working long hours, being responsive, blending work and life, is not anything to shy away from. There is not a lot of history of laziness being rewarded with success._"

I classify these people as a member of the _work hard, not smart_ crew. They get off on the power trip of sucking as
much blood out of their employees as possible, seeing them as resources to exploit and not people to collaborate with.
Capitalist vampires that could give a flying fuck about anyone but themselves. 

Here's the thing: toxic shit like this shuts down the most powerful part of the human brain: the subconscious. Any
creative soul knows that we have our best ideas doing anything but the thing we have the idea about. I was travelling
across the SF Bay Bridge to work, staring at the beautiful bay, which Alcatraz, and the Golden Gate Bridge, when I
came up with the idea that would instantly transform the startup that we were working for, and essential to us 
launching on time. 

The people advocating for this shit are get high off of power, and not a vision. They see ideas as disposable
commodities, to wrap around themselves... crypto... AI... it's all about disrubtion and the exhaultation of the supreme
self... the embodiment of Ayn Rand's porn for sociopaths: Objectivism.

### Imperfect Information

* Physical Exhaustion & Danger: War is conducted by human beings under extreme physical stress, deprivation, and mortal peril. Fear and fatigue degrade the ability of soldiers and commanders to think clearly or execute orders.
* Imperfect Information: What Clausewitz termed the "fog of war." Commanders rarely have a complete or accurate picture of the battlefield. They must make life-or-death decisions based on rumors, delays, and outright misinformation.
* The Resistance of Reality: The physical world imposes constraints. Bad weather, muddy roads, broken-down vehicles, and lost supply trains routinely disrupt the most flawless strategic plans.
* The Independent Will of the Enemy: War is not an exercise against a passive object. It is a clash between two living forces. The enemy constantly works to actively disrupt, deceive, and counter your plans.
* Chance: Pure luck or random coincidence—such as a sudden downpour, a stray bullet hitting a key officer, or a misdelivered message—can derail an operation.

> "_Der Krieg ist das Gebiet der Ungewißheit; drei Vierteile derjenigen Dinge, worauf das Handeln im Kriege gebaut wird, liegen im Nebel einer mehr oder weniger großen Ungewißheit. Hier ist es also zuerst, wo ein feiner, durchdringender Verstand in Anspruch genommen wird, um mit dem Takte seines Urteils die Wahrheit herauszufühlen._"
> 
> "_If we pursue the demands that war makes on those who practice it, we come to the region dominated by the powers of intellect. War is the realm of uncertainty; three quarters of the factors on which action in war is based are wrapped in a fog of greater or lesser uncertainty. A sensitive and discriminating judgment is called for; a skilled intelligence to scent out the truth._"
> 
> On War - Book 1, Chapter 3























Physical Exhaustion & Danger, Imperfect Information, The Resistance of Reality, The Independent Will of the Enemy, Chance

This is an insanely common problem in corporate environments. You'll put a new developer through the nine layers of
hell, yet not even spent a moments preparation on getting things ready for when they show up for their first day of 
work.

You'd be surprised how common this is. I figure you can factor in at least a 2x mult to the cost.

**What's your companies signing bonus?**

**So here's my big idea:** make it standard practice to time how long it takes for everyone who works for you to on
board. Call it your *0 to 60*. Make it a point to figure out how you can reduce that number, and no, AI isn't a valid
answer. Ideally, the solution would be to define and automate every required access and tools required for each role
before they are filled.


