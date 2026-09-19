# The Binary

The library does the work. The binary is the ring announcer: it steps up to
the microphone and says what the library tells it to say.

<!-- bower repo="hellbook" step="kata" file="src/main.rs" -->

```rust
use worlds_simplest_kata::Hello;

fn main() {
    println!("{}", Hello::hello__world());
}
```

## Two crates, one package

Remember the `[lib]` and `[[bin]]` sections of the manifest. Both are named
`worlds_simplest_kata`, and they're compiled as two separate crates. The
binary doesn't get to peek inside the library. It has to `use` it by name,
exactly as any other crate on [crates.io](https://crates.io) would, and it only
sees what the library marks `pub`.

That is why this split is worth the extra file. Your binary is the first
customer of your library's public API. If the API is awkward, `main.rs` is
where you'll feel it first.

`fn main()` is where the program starts. `println!` prints a line to standard
output, filling `{}` with whatever comes after the comma.

> 🥊 **CORNER ADVICE:** When you change the library, the binary doesn't get a
> vote. It either keeps compiling or it doesn't. Keep it in mind every time
> you change a signature.
