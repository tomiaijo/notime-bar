# NoTimeBar

Native macOS menu bar and mobile client for NoTime.

Architecture:

- Rust shared core for NoTime API, models, summaries, entry mutation rules, and OpenAI-compatible assistant actions.
- Swift/AppKit/SwiftUI macOS menu bar app.
- Flutter iOS/Android app in a follow-up implementation slice.
