# Folder Tree Visualizer

Folder Tree Visualizer is a Rust application that generates a visual representation of a project directory.

The application scans folders, builds a tree structure and exports it as Markdown or HTML.

## Features

- Folder tree generation
- Markdown export
- HTML export
- Console preview
- Modular architecture

## Example

```
project/

├── src/

│   ├── main.rs

│   ├── scanner.rs

│   └── report.rs

├── Cargo.toml

└── README.md
```

Run

```bash
cargo run
```

The demo uses an in-memory project structure.
