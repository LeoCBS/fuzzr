# rfzf

A minimal fuzzy finder written in Rust, inspired by the
[fzf](https://github.com/junegunn/fzf) project written in Go.

The goal of this project is to learn Rust through real-world systems work,
exploring:

- fuzzy matching algorithms
- stdin streaming
- concurrency
- performance
- CLI ergonomics
- idiomatic Rust architecture

This is **not a full clone of fzf**, but an educational reimplementation
focused on learning Rust and high-performance systems design.

---

## ✨ What rfzf does

`rfzf` reads lines from stdin, applies fuzzy matching against a query,
and prints the best ranked results.

Example:

```bash
cat words.txt | rfzf hello
```

Output:

```
hello
hollow
hero
```

The search engine uses a subsequence scoring algorithm and runs in parallel
for performance.

---

## 🚀 Installation

Clone the repository:

```bash
git clone https://github.com/your-username/rfzf
cd rfzf
```

Build:

```bash
cargo build --release
```

Executable:

```
target/release/rfzf
```

---

## ▶ Usage

```bash
cat file.txt | rfzf <query>
```

Limit results:

```bash
rfzf hello --limit 5
```

---

## 🧪 Tests

Run all tests:

```bash
just test
```

Unit tests:

```bash
just test-unit
```

Integration tests:

```bash
just test-int
```

---

## 🛠 Development workflow

This project uses a **justfile** as a task runner.

Common commands:

```bash
just build
just run args="hello"
just test
just lint
just fmt
just check
```

`just` replaces Makefiles with a modern and predictable syntax.

Install just:

👉 https://github.com/casey/just

---

## 🧠 Project goals

This project exists to:

- deeply learn Rust
- study fuzzy search algorithms
- explore safe concurrency
- understand performance without GC
- build modern CLI tools

It is not intended as a drop-in replacement for fzf,
but as a learning-focused systems project.

---

## 📌 Inspired by

- fzf (Go)
- modern CLI tools like ripgrep and bat
- Unix philosophy: small, fast, composable tools

---

## 🦀 Rust stack

- clap → CLI parsing
- rayon → parallel processing
- std::io → efficient streaming

---

## 📄 License

MIT



