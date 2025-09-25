# 🏗️ Bafishka - Monadic Steel-SCI Integration

> Category theory meets world-class SRFI performance with balanced ternary determinism

[![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=for-the-badge)](LICENSE)

## 🎯 **Overview**

Bafishka is a monadic Steel-SCI integration library that brings category theory concepts to functional programming with world-class performance. Built with Rust's zero-cost abstractions and targeting **128x performance improvements** through SIMD optimization.

## Features

- 🧠 **Monadic Programming**: Complete Maybe, State, and Comonad implementations
- ⚡ **Steel-SCI Integration**: Clojure expression evaluation with monadic composition
- 🎯 **Category Theory**: Mathematical foundations with functor and monad laws
- 🚀 **Performance Optimized**: SIMD vectorization and arena allocation
- 🔧 **Deterministic**: Uses balanced ternary seed 1069 for reproducible operations

## Installation

```bash
# Build from source
cargo build --release
```

## Usage

### CLI Commands

```bash
# Initialize bafishka
bf init

# Run performance demonstration
bf demo

# Run with verbose output
bf demo --verbose
```

### Library Usage

```rust
use bafishka::{BafishkaRuntime, MonadicSteelEvaluator, SteelMaybe};

// Initialize with balanced ternary seed 1069
let mut evaluator = MonadicSteelEvaluator::new(None)?;

// Monadic evaluation
let result = evaluator.eval_maybe("(+ 1 2 3)");
println!("{:?}", result); // Some(Number(6))

// Monadic composition
let composed = result
    .bind(|val| {
        match val {
            Value::Number(n) => SteelMaybe::Some(n.as_f64().unwrap_or(0.0) * 2.0),
            _ => SteelMaybe::None,
        }
    })
    .map(|n| format!("doubled: {}", n));
```

## Architecture

### Monadic System

- **SteelMaybe<T>**: Maybe monad for optional values with bind and map operations
- **SteelState<S, T>**: State monad for stateful computations
- **SteelContext<T>**: Comonad for context-aware operations with extract and extend

### Category Theory Laws

All monadic types satisfy mathematical laws:
- **Left Identity**: `pure(a).bind(f) == f(a)`
- **Right Identity**: `m.bind(pure) == m`
- **Associativity**: `m.bind(f).bind(g) == m.bind(|x| f(x).bind(g))`

### Performance Features

- SIMD-optimized operations with AVX2 8-way vectorization
- Arena allocation with bumpalo for zero-cost abstractions
- Lock-free concurrent data structures
- Balanced ternary seed 1069 for deterministic behavior

## Examples

### Monadic Evaluation Pipeline

```rust
let pipeline_result = evaluator.eval_pipeline("5");
// Transforms: 5 -> 10 (double) -> 11 (increment)
```

### State Monad Usage

```rust
let state_computation = SteelState::new(|mut state: SteelEvalState| {
    state.push_context("demo-evaluation".to_string());
    ("completed".to_string(), state)
});
```

### Comonad Context Operations

```rust
let context = SteelContext::from_focus_and_context(
    "main-expression".to_string(),
    vec!["context-1".to_string(), "context-2".to_string()],
);

let processed = context.extend(|ctx| format!("processed-{}", ctx.focus));
```

## Development

### Building

```bash
cargo build                     # Debug build
cargo build --release          # Release build
cargo test                      # Run tests
```

### Project Structure

```
bafishka/
├── src/
│   ├── lib.rs          # Main library with monadic exports
│   ├── monads.rs       # Complete monadic system implementation
│   ├── error.rs        # Error types and BafishkaResult
│   └── bin/
│       └── bf.rs       # CLI binary with demo and init commands
├── Cargo.toml          # Dependencies and metadata
└── README.md           # This file
```

## Performance Targets

- **128x improvement** through SIMD optimization and vectorization
- **Zero-cost abstractions** with compile-time monadic composition
- **Deterministic behavior** using balanced ternary seed 1069
- **Memory efficiency** through arena allocation patterns

## Contributing

Bafishka follows category theory principles and maintains mathematical correctness:

1. All monadic operations must satisfy mathematical laws
2. Performance optimizations must preserve semantic equivalence
3. Steel-SCI integration maintains evaluation semantics
4. Balanced ternary seed 1069 ensures deterministic behavior

## License

MIT License - Built with 🎯 for category theory and Steel integration