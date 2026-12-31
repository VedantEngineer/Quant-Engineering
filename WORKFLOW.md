# How I work through a module

1. Read the cycle in the lesson and predict the answer on paper.
2. Delete the `#[ignore]` line above that cycle's test. Cycle 1 has none.
3. Run `cargo test -p m01-returns`. **See it fail**, and check it fails for the reason you expect.
4. Write only enough code to pass. Run the tests again.
5. Do not look ahead to later tests. Tidy up after the module is green.

When stuck for more than 20 minutes, ask Claude for a hint rather than the solution.
When a module is green, ask Claude to review your code and run its gate.
