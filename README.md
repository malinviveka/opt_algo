# Project for the Course "Optimization Algorithms"


### Project Structure
```
opt_alg_programming_project/
├── main.rs              // entry point: starts GUI or test environment
├── algos/               // GENERIC, knows nothing about rectangles
│   ├── mod.rs
│   ├── local_search.rs  // local_search<S, N: Neighborhood<S>>(...)
│   └── greedy.rs        // greedy<...>(...) using traits only
├── binpack_problem/             // the concrete problem: rectangle packing
│   ├── mod.rs
│   ├── model.rs         // Rect, Instance, Solution, Placement
│   └── validate.rs      // validity check, objective, lower bound
├── generator.rs         // random instance generator
├── strategies/          // concrete GREEDY pieces for rectangles
│   ├── mod.rs
│   ├── placement.rs     // how a rectangle is placed into a box (bottom-left etc.)
│   └── orderings.rs     // selection strategy 1 (by area), 2 (by longest side)
├── neighborhoods/       // concrete LOCAL SEARCH neighborhoods for rectangles
│   ├── mod.rs
│   ├── rule_based.rs    // permutations + greedy decoder
│   ├── geometric.rs     // moving rectangles directly
│   └── overlap.rs       // geometric with allowed overlap
├── testenv.rs           // test environment: runs everything, logs value + CPU time
└── gui.rs               // egui window and visualization
```
