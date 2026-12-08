# Website to catalogue a friend's collection of fanta cans

Meant as a birthday present to replace his unweildy `.xlsx` file

## Developing

The site is built using the [Leptos framework](https://leptos.dev/), which also has a [book](https://book.leptos.dev/).

### Running the development build

### Building

- Rust (stable), installed with [rustup](https://rustup.rs)
- The WebAssembly target, needed for the browser half of the app:
  ```bash
  rustup target add wasm32-unknown-unknown
  ```
- cargo-leptos, which builds the server and browser halves and runs Tailwind:
  ```bash
  cargo install cargo-leptos --locked
  ```
- Optional: `sqlite3`, for looking at the database or clearing sessions.

### First-time setup

- Create a password hash for the admin login:
   ```bash
   cargo run --example hash_password --features ssr
   ```
- Make a file called `.env` in the project root and paste that line into it.
  Remeber to add the single quotes to escape the `$` properly and make sure to not commit it.

You don't need to create the database by hand, it's automatically created and filled at runtime.

### Running

```bash
cargo leptos watch
```

`watch` is neat because it constantly rebuilds when a file is changed.

### Useful bits

- Log out all admin sessions (for example after changing the password):
  ```bash
  sqlite3 data/collection.db "DELETE FROM sessions;"
  ```
- Changing the password: make a new hash (step 2), replace the line in `.env`,
  restart `cargo leptos watch`, then clear the sessions as shown above.
- Release build: `cargo leptos build --release`

