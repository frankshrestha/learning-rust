# Learning Rust

## Installation

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Create a package

```sh
cargo new --vcs none --name <package-name> <path>
```

## Variables

- Declared with `let`
- `Immutable` by default
- Make mutable with `mut`

## Constants

- Declared with `const`
- Can only be set to an expression
- Valid for the entire time within the declared scope

## Shadowing

- Declare a variable with an existing variable name
