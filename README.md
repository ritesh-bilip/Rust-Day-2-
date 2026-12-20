# 🦀 Rust Programming: Ownership and Borrowing

This repository contains my Rust learning exercises, focusing on ownership, borrowing, references, variable scope, and memory management.

## 📚 Topics Covered

### 1. Variables and Data Types
- Declaring variables using `let`
- Understanding immutable and mutable variables
- Explicit type annotations (`u8`, `String`, `usize`)
- Difference between primitive and heap-allocated data

### 2. Variable Scope
- Understanding local and outer variable scopes
- Accessing variables inside nested blocks
- Variable lifetime within a scope
- Automatic cleanup when variables go out of scope

### 3. Ownership in Rust
- Understanding Rust's ownership system
- Ownership transfer between variables
- Move semantics with `String`
- Understanding why moved values cannot be reused
- Memory management without a garbage collector

### 4. Copy vs Move
- Copy behavior of primitive types like `u8`
- Move behavior of `String`
- Understanding the `Copy` trait
- Difference between copying and transferring ownership

### 5. Ownership in Functions
- Passing values to functions
- Ownership transfer through function arguments
- Understanding how function calls affect ownership
- Difference between passing `String` and primitive types

### 6. Cloning in Rust
- Using `.clone()` to create independent copies
- Preserving ownership of the original variable
- Understanding cloning vs moving
- Passing cloned strings to functions

### 7. Borrowing and References
- Understanding borrowing in Rust
- Creating immutable references using `&`
- Passing references to functions
- Accessing data without transferring ownership
- Using `&String` as a function parameter

### 8. Mutable References
- Declaring mutable variables using `mut`
- Creating mutable references using `&mut`
- Modifying strings through mutable borrowing
- Understanding `push_str()`
- Preserving ownership while modifying data

### 9. String Operations
- Creating strings using `String::from()`
- Finding string length using `.len()`
- Appending text using `.push_str()`
- Understanding owned strings

### 10. Functions in Rust
- Defining functions using `fn`
- Passing arguments by value
- Passing arguments by reference
- Returning values using `-> usize`
- Understanding function parameters and return types

### 11. Cargo and Project Structure
- Understanding `Cargo.toml`
- Organizing multiple Rust source files
- Configuring multiple binary targets using `[[bin]]`
- Running individual binaries using `cargo run --bin`
- Managing multiple practice programs within one project

## 🚀 Running the Programs

### Run the Main Ownership Program
cargo run --bin ownership_program

### Run the Test Program
cargo run --bin test

### Run String Length Using Clone
cargo run --bin length

### Run String Length Using References
cargo run --bin length_ref

## 🎯 Learning Outcomes

Through these exercises, I have gained a practical understanding of:

- How Rust manages memory through ownership
- How ownership moves between variables and functions
- How copying differs from cloning
- How borrowing prevents unnecessary ownership transfers
- How immutable and mutable references work
- How to modify data safely through mutable borrowing
- How variable scope affects resource management
- How to organize and execute multiple Rust programs using Cargo

## 🛠️ Technologies Used

- Rust
- Cargo
- Visual Studio Code
