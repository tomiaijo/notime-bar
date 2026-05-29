# NoTimeBar

Native macOS menu bar and mobile client for NoTime.

Architecture:

- Rust shared core for NoTime API, models, summaries, entry mutation rules, and OpenAI-compatible assistant actions.
- Swift/AppKit/SwiftUI macOS menu bar app.
- Flutter iOS/Android app in a follow-up implementation slice.

## Development

Run the Rust core tests:

```bash
cargo test -p notime-core
```

Compile and test the portable Swift menu bar core with Docker:

```bash
apps/macos-bar/Scripts/test_swift_linux.sh
```

Package the macOS menu bar app on a Mac:

```bash
cd apps/macos-bar
./Scripts/package_macos_app.sh
open build/NoTimeBar.app
```
