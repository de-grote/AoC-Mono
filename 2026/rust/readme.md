# AOC 2025

---

My solutions for [advent of code 2026](https://adventofcode.com/2026).

This year I'll be doing it in rust again.

---

### How to run:

Use ``cargo run -- -h`` to see all options.

Use ``cargo run -- --day=1 --part=1 solve`` or ``cargo run -- -d1 -p1`` to run a specific day and part,

Use ``cargo run -- all`` to run all days and see how fast they all get solved.

When day isn't specified or 0 it will default to the current day of the month but only in december.

Use ``cargo run -- -d1 fetch-input`` to get the input and load it in the correct place.

Use ``cargo run -- -d1 fetch-all-input`` to get the inputs for all days up until the specified day which aren't already downloaded.

To use fetch input you must have a `.env` file in the root folder containing a session token, you can get one by searching through the requests under the network tab in your browser (I don't know about a better method).

```env
SESSION="your_token_here"
```

The cli will also tell you how long it took to run the code, and if it was on debug or release mode

You can also use ``cargo test`` to run the test with the provided test cases.
When I'm developing I like to use ``bacon`` to automatically run the tests while programming,
this does require the [bacon](https://crates.io/crates/bacon) crate.

---

### My thoughts on each day

A bit of text describing my experience with creating a solution for a specific day.

* day 1: I decided to reuse the exact same template as last year since I remembered about AoC just 6 hours before it started.

* day 2: Can be optimized a bit more with some math, but why bother when there's a perfectly fine part 1 solution?

* day 3: Getting those diagonal lines just right took way too long to adjust.

* day 4: Carried by having a good stl and itertools.

* day 5: Shoutout to the people who did this without converting the numbers to string.

* day 6: I tried to do some fancy matrix multiplication stuff for part 2, but then I remembered I have no clue how that works.

* day 7: I had to install Z3 for this one, and it took 7 hours, another day wasted...

* day 8: This has to be the worst encryption to use.

* day 9: My code is a fire hazard with all these matches.

* day 10: The code for part 2 takes about 15m to run, but I spend about 15m writing it so it's a fair balance.

* day 11: I love my ranges, they're so inclusive <3.

* day 12: Nice puzzle to end this year with, can't wait for next year!

---

Thanks for reading!