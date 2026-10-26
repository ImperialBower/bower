# The Command Line Perspective - scratch

When I code I like to be able to play with my code. While I am a fanatic about testing, there
is a fundamental weakness in unit testing: all unit tests are self fulfilling prophecies.As a 
developer, you need to convieve it, to create it. The thing is, visualizing things is something
that can be rather challenging for people. We have so many built in preconceived notions, and
compound on top of the the fact that the human brain can be very bad at picturing things it has 
never seen before. This is why I always have a command line perspective on my core libraries. 

As a [100x Hackerman](https://www.youtube.com/watch?v=1uvr7CJazqE) (aka lazy), I don't have time to write my own command line 
parser, so I loop for the standard for whatever language I am coding in at the moment. For Rust, that's
the clap library, so let's get the clap!

```shell
$> cargo add clap
```

This will add the library to our Cargo.toml in a dependencies section:

```toml
[dependencies]
clap = "4.6.7"
```

The problem is that we won't be needing it in our main library since it's for the command line, and
we're writing a library, so let's move it to our dev dependencies:

<!-- bower repo="rust4failures" step="command_line_pk" file="Cargo.toml" op="region" region="dev-dependencies" msg="Adding clap library" -->

```toml
[dev-dependencies]
clap = "4.6.7"
```
## Enter our Scratch Pad




