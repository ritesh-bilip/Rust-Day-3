# 🦀 Rust Programming: Arrays and Vectors

This repository contains my Rust learning exercises focused on arrays, vectors, ownership, borrowing, and working with collections through functions.

## 📚 Topics Covered

### 1. Arrays in Rust
- Understanding arrays and their fixed size
- Declaring arrays using `[type; size]`
- Initializing arrays with values
- Creating arrays of integers (`u8`)
- Creating arrays of string slices (`&str`)
- Accessing array elements using indexing
- Printing arrays using the `{:?}` debug formatter

### 2. Mutable Arrays
- Declaring mutable arrays using `mut`
- Modifying array elements
- Understanding mutable and immutable arrays
- Updating array values through functions

### 3. Arrays and Function Parameters
- Passing arrays to functions
- Understanding array copying for Copy element types
- Passing arrays using mutable references (`&mut`)
- Understanding the difference between copying and borrowing
- Modifying the original array through a function

### 4. Borrowing and References
- Understanding immutable references (`&`)
- Understanding mutable references (`&mut`)
- Borrowing collections without transferring ownership
- Accessing borrowed data inside functions
- Using references to avoid unnecessary copying

### 5. Vectors in Rust
- Understanding vectors as dynamically sized collections
- Creating vectors using `Vec::new()`
- Creating vectors using the `vec![]` macro
- Declaring vectors with explicit types (`Vec<i32>`)
- Creating vectors containing string slices (`Vec<&str>`)
- Understanding the difference between arrays and vectors

### 6. Mutable Vectors
- Declaring mutable vectors using `mut`
- Adding elements using `.push()`
- Understanding vector ownership
- Exploring how vectors can be modified

### 7. Passing Vectors to Functions
- Passing vectors using immutable references (`&Vec<T>`)
- Reading vector elements without transferring ownership
- Understanding why immutable references prevent modification
- Preserving access to the original vector after function calls

### 8. Rust Functions
- Defining functions using `fn`
- Passing arrays and vectors as arguments
- Understanding function parameters
- Working with mutable and immutable references

### 9. Printing and Debugging Collections
- Printing arrays using `println!()`
- Printing vectors using the `{:?}` formatter
- Displaying collection values before and after function calls

## 🎯 Learning Outcomes

Through these exercises, I learned:

- How to create and initialize arrays and vectors
- How fixed-size arrays differ from dynamically sized vectors
- How to access and modify array elements
- How to pass collections to functions
- How to use mutable references to modify original data
- How immutable borrowing protects data from modification
- How Rust's ownership and borrowing rules apply to collections
- How to preserve access to collections after function calls

## 🛠️ Technologies Used

- Rust
- Cargo
- Visual Studio Code
