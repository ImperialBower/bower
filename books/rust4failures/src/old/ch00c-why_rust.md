# Why Rust?

I guess I'm a bit of a fuddy duddy when it comes to chosing programming languages. 

Bash for the basic shell shit. Perl for the most complicated shell shit. PHP to serve up web page shit.
_Not that Java Server Pages sheit, or ASP sheit. Slow as fuck over-thought sheit. PHP rocks for this. It still does.
Zuckerberg maybe be a fizznottle, but he was right to stick to it all those years ago._ TypeScript for scripting the web
page shit. _Not for backend shit. NOT NOW NOT NEVER. Get that sheit out of my servers._

JavaScript only for front end shit if you know what the fuck you are doing and don't pass out when you see ===. Many 
moons ago I wrote a library I called MasterQuery. The company I was working for decided long before I got there that
they wanted their fat data services to have a different API for each type of market they were serving becuase they were
fucking idiots. Everyone building front ends for customers would have to wade through the is it this API or that API
and it was a stupid pain in the ass. 

> ASIDE: Actually, it's one of my favorite pains in the ass. The single decision early on that ends up fucking the
> software developers over and over in the ass because somebody to busy to use his brain didn't have time to actually 
> consider WTF beyond the next time he takes a crap, so you're just stuck with it. 
> 
> I collect these things. My fav was company where they decidide on their core identity table to all for duplicate 
> email addresses in the rows because some employees in Latin America didn't have email. (Imagine not having email! How
> sweet would that be?!!) So for years they build application after application all linked to that core table building
> up this nightmare state like a cancer slowly eating away everyones time. 
> 
> Every year, the company would try to purge themselves of this issue, only to have all of their applications come 
> crashing down in a beautiful shit show, upon which they would roll everything back and act like nothing had ever
> happened until some other bright boy decided that he would conquer this white whale.

So, me, being a web geek way, who was spending way to much with the David Flanagan's O'Reilly JavaScript books instead
of dealing with my life, build this API that used [prototypes](https://en.wikipedia.org/wiki/Prototype-based_programming) as like a
skeleton key instantly rewrite things so that tne other devs could spend more time talking about last night's episode of
[Lost](https://en.wikipedia.org/wiki/Lost_(TV_series)) instead of doing pointless work. It was cool. 

SQL for SQL shit. SQL is making a comeback baby. I know these data scheisters are all about the Spark data swamps with
their unstructured composting power, but trust me, organize your data unless you got a really really good reason not to.
There was this period of time where the latest latest and greatest tech fad was the MEAN stack: MongoDB, Express.js,
Angular, and Node.js with MongoDB being its NoSQL database backbone, which had the wonderful side-effect of creeting
one of my favorite developer anti-patterns:

> ANTI-PATTERN: _Having your smartest developers solving the stupidest shit_

See, datastores like MongoDB have this wonderful property that I call Feeding The Beast™. 

The Beast™ is the hunger that sits inside every suit that's trying to get developers to get their brilliant turn blossom
ideas into polished shit diamonds so that they can become the next sociopathic billionaire to be invited to the 21
century's version of Epstein Island. _It's in Argentina now, right? I hear it's in Argentina._ 

The thing is that if developers don't feed the beast, the beast eats the developers. So, you have to feed the beast. 
By throwing out all those pesky weeks of actually designing structured data in actually grown up databases, you can
just projectile vomit JSON into MongoDB, and badabing, you got yourself an application. Yay!!! 

Fast forward three months in the future as The Beast™ screams at you about how suddenly everyone's address is 
suddenly being displayed in Cuneiform, and your [10x Hackerman](https://www.youtube.com/watch?v=1uvr7CJazqE) is
crouched over a terminal wishing he was back working at his uncle's plumming business. 

See, decisions made while The Beast™ is breathing down your neck tend to create what I call The Curve™. It's that ever
growing pile of technical debt that as it compounds, make everyone who doesn't actually do shit more and more
start yelling at everyone who does do shit that they need to work longer and longer hours so that they can keep their
Z Zombinator investors from shit canning everyone back to Ohio. My whole career has been Inverting The Curve™. Desinging
systems architected in a way that enable acceleration of teams as they grow. 

## Inverting The Curve™

Here are the key principals Inverting The Curve™:

1) **The Beast™ doesn't know what the fuck it wants.** Until it sees it, it will constantly change its mind, and after 
it seeis it it will change its mind again, so assume that it is a toddler without object permanance and design things
so that it's easy to change things frequently.

2) **[Master your domain](https://www.youtube.com/watch?v=oi68hPMinAI).** Define the dimensions and textures of your data like your life depended on it, because
it does. Kids, this is your business. I can't tell you how little "stakeholders" usually know about their business's
domain from a data perspective. You would think that given how this data shit is taking over the world, that they'd
spend some time actually learning it, but people like that are unicorns. 

3) **Test your shit.** This is a big one. I used to think my shit doesn't stink, but it does, and so does yours, so test that shit.

4) **And its counterpart: learn from your failures.** This is a big one. There are two kind of systems... learning 
systems and blame systems. Most places run by The Beast™ are blame systems. All they care about is finding out who was
responsible for when something went wrong, so they can blame them to avoid some bigger The Beast™ blaming them for it.
All that matters is that they aren't seen holding the bag. 

Learning systems treat each failure as an opportunity to learn how to make their system better. As they build, they grow
and as they grow the accelerate. The Beast™ just wants to go fast. It doesn't care how it gets there, and certainly 
doesn't give a fuck about safety. Just go fast and don't crash. The problem is, you will always crash, which is why
you work smart, and not just hard. You go slow and you accelerate. You take the time to learn from your failures.

## Meanwhile, Back at the Ranch

Python for data shit. If you haven't noticed, Python is taking over the world. As soon as they started rebranding
machine learning people as Data Scientists and offering them millions in equity, Python has exploded. Now don't get me
wrong. I love Python... but I also hate what it has become. If there is any programming language that can be linked
back to all the fucking toxic shit that it currently taking over the world, it's Python. It's problem: it's too fucking
easy. You don't have to plan shit. Just copy some code, or better yet, have ChatClaudemire farm every webpage and repo
on the planet, and shove it into a giant water and electricity sucking noise generator sitting behind your Aunt Thelma's
back yard and via Tokenization, Transformers, and Inference creates the code that tells you how many members of Congress
spend time staring at Hassan Piker's junk. With great power comes great responsibility, and I'm sorry, but by definition
if you're in the top 0.000065% or the population, you are by definition not taking responsibility for jack shit.

Still, while Python is good at world ending stupid data problem solving, it's sheit for serving up webpages, or web APIs
or anything that would be done better and easier by any other fucking language. It's the Minecraft of programming
languages. Stop trying to get it to be Final Fantasy XIV.

Java or C# for corporate shill shit. Honestly, if you want to kick back and code stupid, these languages are for you. 
They give corpos warm fuzzy because it's easy to find developers who know how to code in them. Microsoft and Sun 
Microsystems really did a good job of selling these languages, so if you want to sleep through your career safe in
a mid salary, these are your goto guys. Honestly, Java is like a warm fuzzy blanket to me. I get great comfort in 
coding needless getters and setters. 

Go for backend shit. Go is like the anti-rust. Go gets things done, while Rust does everything it can to make sure
you don't fuck shit up. You can tie yourselves in knots in Rust. Go is some simple shit that knows you need to fan out
and unleash hell on your backend. Respect. 

C for embedded and core shit. Seriously, Linus is coding in it. Its the foundation of so much. Stop trying to replace
it.

C++ for game shit (Maybe). When I started programming C++ seemed like the pinacle of programming languages. TBH, the
fact that I contributed to the [EVerest Linux Foundation project](https://github.com/EVerest) coding in the language
is one of the highs of my career. Still, I would never choose it as a programming language for a project, as much
as I love some of its creations. 

Elixir for manic shit. Now I love me some Ruby. I've coded some fun shit in it, and have a special place in my heart
for the creators of [RSpec](https://en.wikipedia.org/wiki/RSpec), but I think the Pragmatic Programmers crew is right, 
that [Elixir](https://pragprog.com/) is the future. I know some hard core devs that can make that shit sing, and it
I was doing a startup, I would seriously consider it. (Seeing Rails on a Startup's stack is a big red flag for me. Talk
to some people who had to dig themselves out of that hole.)

Rust... Rust for...

Here's the thing. My entire career I've been saying we've been building enterprise software wrong. They joke I've been
telling for the last 20 years is that we're picking out the tiles in the bathroom before we design the scaffolding. 

When I started this project, I wanted to create something that would embody the ideas that have laid dormant inside my
head as I go about my professional business cleaning up other people's programmatic shit. 

The big thing that kicked off my interest in Rust was [Web Assembly](https://webassembly.org/). Maybe it was
I want something that can be used for Web Assemb

unning on lean FreeBSD
servers it was smoking fast. Given that I was an idiot, I wanted to learn "professional" programming languages used
by real companies, 


At my first job

For most of my programming life, I stumbled across the languages I used. In high school I was
blessed to have gone to high school in an era where teachers had the freedom to be creative,
and so our
Physics and Calculus teaher 

Making $7 an hour 