# Move Parallel Test Simulator | ILE Labs

An advanced static analysis engine designed for Aptos Move developers to detect, analyze, and resolve Block-STM resource conflicts locally before deployment.

Built for the **Aptos Foundation Developer Grants Program**.

---

## 📖 Overview: What is this project all about?

Aptos achieves its industry-leading high throughput via **Block-STM**, a parallel execution engine that processes transactions concurrently. However, if multiple transactions attempt to write to the same global resource (a Write-Write conflict), Block-STM is forced to abort the conflicting transactions and re-execute them sequentially. This eliminates the benefits of parallelism and causes network bottlenecks.

Currently, developers only discover these bottlenecks *after* deploying to testnet or mainnet under heavy load. The **Move Parallel Test Simulator** solves this by analyzing compiled Move bytecode (`.mv` files) locally. Without executing the VM, it statically "X-rays" the code to predict exactly which transactions will collide, outputting comprehensive reports and automated fix suggestions. 

### Key Features
- **Pairwise Collision Matrix**: Mathematically cross-references Read/Write sets to detect exact `W-W` (Write-Write) and `W-R` (Write-Read) conflicts.
- **MVCC Aware**: Safely ignores `R-W` (Earlier Read, Later Write) conflicts, perfectly mirroring the Aptos MVCC (Multi-Version Concurrency Control) logic to prevent false positives.
- **CI/CD Ready**: Outputs raw JSON and triggers exit code `1` upon detecting conflicts, stopping unoptimized code from merging in GitHub Actions.
- **Heuristics Engine**: Suggests specific refactors (e.g., using `aptos_framework::aggregator_v2` for global counters).

---

## 🏗️ Project Architecture (What's in the box?)

The engine is written in pure Rust and acts as a lightweight standalone binary or a pluggable library. 

- `src/xray.rs` (**The Bytecode Scraper**): Uses the `move-binary-format` crate to deserialize `.mv` files. It recursively parses functions and instruction loops to map out exactly which global resources are read from or written to.
- `src/conflict_engine.rs` (**The Collision Matrix**): Ingests the access sets and runs an $O(N^2)$ algorithmic check across all transactions to find speculative execution hazards.
- `src/models.rs` (**Domain Models**): Houses the core data structures like `ConflictReport`, `ConflictPair`, and `TransactionAccessSet`.
- `src/reporter.rs` (**The CLI UX**): Provides a beautifully colorized terminal output for developers, or a minified JSON stream for machines.
- `src/lib.rs` (**The Bridge API**): Exposes the `ParallelSimulator` trait, allowing third-party tools (like testing frameworks) to run simulations directly in memory.
- `movetest-toolkit/` (**The Implementation Example**): A sub-project demonstrating how the simulator effortlessly integrates into a standard developer tool via a single `--parallel-sim` flag.

---

## ⚙️ Setup Instructions

### Prerequisites
1. **Rust & Cargo**: Make sure you have the Rust toolchain installed.
2. **Aptos CLI**: Required to compile the initial Move code.

### Installation
1. Clone the repository:
   ```bash
   git clone 
   cd move-parallel-sim
   ```
2. Build the engine:
   ```bash
   cargo build --release
   ```
The compiled binary will be available at `target/release/move-sim`.

---

## 🧪 Testing the Engine

We have included a full suite of automated Rust tests to verify the internal Conflict Matrix logic.

Run the standard test suite:
```bash
cargo test
```

### The 60-Second Proof of Concept
We have included vulnerable, unoptimized Move code in the `examples/` directory.

1. **Compile the example contract**:
   ```bash
   aptos move compile --save-metadata
   ```
2. **Run the simulator**:
   ```bash
   cargo run -- run \
     --txs "build/*/bytecode_modules/*.mv" \
     --module "build/*/bytecode_modules/*.mv" \
     --explain
   ```
**Expected Outcome**: The tool will catch the `W-W` conflict on the `ProtocolStats` resource and print an explanation advising the use of `aptos_framework::aggregator_v2`.

---

## 💻 How to Use It (CLI)

The CLI is designed to be used directly by developers analyzing a fresh batch of compiled Move artifacts.

### 1. Developer Mode (Human Readable)
Analyze transactions and get plain-English fix suggestions:
```bash
cargo run -- run \
  --txs "path/to/transactions/*.mv" \
  --module "path/to/modules/*.mv" \
  --explain
```

### 2. CI/CD Pipeline Mode (Machine Readable)
In GitHub Actions, you don't want colors or text, you want raw data and exit codes.
```bash
cargo run -- run --txs "path/to/transactions/*.mv" --json
```
*Note: If conflicts are found, the program immediately exits with code `1`, which automatically stops the CI deployment.*

---

## 🔌 Implementation (The API Bridge)

The real power of this project is that it can be deeply embedded into existing Aptos testing frameworks. We have included `movetest-toolkit/` to demonstrate this.

If you are building an Aptos IDE, a local testnet tool, or a continuous integration bot, you can integrate the core logic via our `ParallelSimulator` trait.

### 1. Add to your `Cargo.toml`
```toml
[dependencies]
move-parallel-sim = { path = "../move-parallel-sim" }
```

### 2. Import and Hook
```rust
use move_parallel_sim::run_simulation;

fn main() {
    let artifacts = vec!["build/bytecode_modules/*.mv".to_string()];
    
    // Run the engine completely in-memory
    match run_simulation(artifacts, vec![]) {
        Ok(report) => {
            if report.total_conflicts > 0 {
                println!("Parallel bottleneck detected!");
                std::process::exit(1);
            }
        }
        Err(e) => println!("Error: {}", e),
    }
}
```
For a complete working example of this implementation, navigate to the `movetest-toolkit/` directory and run `cargo run -- --parallel-sim`.
