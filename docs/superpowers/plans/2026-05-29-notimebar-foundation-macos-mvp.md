# NoTimeBar Foundation And Chat-First macOS MVP Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the shared Rust foundation and a first native macOS menu bar MVP that can log into NoTime, open a compact chat command bar, and execute confirmed add/edit/delete/query actions from an OpenAI-compatible API.

**Architecture:** Rust owns NoTime domain behavior, API calls, summaries, entry mutation rules, OpenAI-compatible chat requests, and structured assistant actions. Swift owns the macOS `NSStatusItem`, SwiftUI command panel, Keychain storage, settings storage, confirmations, and native app lifecycle. Flutter mobile is planned as a follow-up slice after the Rust core and macOS binding shape are stable.

**Tech Stack:** Rust, reqwest, serde, serde_json, chrono, thiserror, tokio, wiremock, UniFFI, Swift/AppKit/SwiftUI, macOS Keychain, OpenAI-compatible chat completions API.

---

## Prerequisites

This repository is currently empty except for planning docs and is not initialized as git. The local environment used to create this plan does not expose `cargo`, `swift`, or `flutter` on `PATH`.

Before implementation, run the toolchain check:

```bash
command -v cargo
command -v rustc
command -v swift
command -v flutter
```

Expected for this plan:

- `cargo` and `rustc` are present for Rust core work.
- `swift` is present on macOS for the menu bar app.
- `flutter` can be absent for this MVP plan; mobile gets its own follow-up plan.

## File Structure

```text
Cargo.toml
README.md
.gitignore
crates/notime-core/Cargo.toml
crates/notime-core/src/lib.rs
crates/notime-core/src/types.rs
crates/notime-core/src/error.rs
crates/notime-core/src/summary.rs
crates/notime-core/src/mutation.rs
crates/notime-core/src/client.rs
crates/notime-core/src/assistant.rs
crates/notime-core/tests/types_test.rs
crates/notime-core/tests/summary_test.rs
crates/notime-core/tests/mutation_test.rs
crates/notime-core/tests/client_test.rs
crates/notime-core/tests/assistant_test.rs
crates/notime-uniffi/Cargo.toml
crates/notime-uniffi/src/lib.rs
crates/notime-uniffi/src/notime.udl
apps/macos-bar/Package.swift
apps/macos-bar/Sources/NoTimeBarApp/main.swift
apps/macos-bar/Sources/NoTimeBarApp/AppDelegate.swift
apps/macos-bar/Sources/NoTimeBarApp/StatusItemController.swift
apps/macos-bar/Sources/NoTimeBarApp/NoTimeStore.swift
apps/macos-bar/Sources/NoTimeBarApp/KeychainTokenStore.swift
apps/macos-bar/Sources/NoTimeBarApp/PanelRootView.swift
apps/macos-bar/Sources/NoTimeBarApp/LoginView.swift
apps/macos-bar/Sources/NoTimeBarApp/TodayView.swift
apps/macos-bar/Sources/NoTimeBarApp/ChatCommandView.swift
apps/macos-bar/Sources/NoTimeBarApp/ConfirmationView.swift
apps/macos-bar/Sources/NoTimeBarApp/AssistantSettingsView.swift
apps/macos-bar/Tests/NoTimeBarAppTests/NoTimeStoreTests.swift
```

## Task 1: Initialize Repository And Workspace

**Files:**
- Create: `Cargo.toml`
- Create: `.gitignore`
- Create: `README.md`

- [ ] **Step 1: Initialize git repository**

Run:

```bash
test -d .git || git init
```

Expected: repository has a `.git` directory.

- [ ] **Step 2: Add Rust workspace manifest**

Create `Cargo.toml`:

```toml
[workspace]
members = [
    "crates/notime-core",
    "crates/notime-uniffi",
]
resolver = "2"

[workspace.package]
edition = "2021"
license = "BSD-3-Clause"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "warn"
todo = "warn"
dbg_macro = "warn"
```

- [ ] **Step 3: Add root ignore rules**

Create `.gitignore`:

```gitignore
/target/
/.build/
/.swiftpm/
/.dart_tool/
/build/
*.xcuserstate
*.DS_Store
```

- [ ] **Step 4: Add project README**

Create `README.md`:

```markdown
# NoTimeBar

Native macOS menu bar and mobile client for NoTime.

Architecture:

- Rust shared core for NoTime API, models, summaries, entry mutation rules, and OpenAI-compatible assistant actions.
- Swift/AppKit/SwiftUI macOS menu bar app.
- Flutter iOS/Android app in a follow-up implementation slice.
```

- [ ] **Step 5: Commit**

Run:

```bash
git add Cargo.toml .gitignore README.md docs/superpowers
git commit -m "docs: add hybrid architecture plan"
```

Expected: commit succeeds.

## Task 2: Build notime-core Types

**Files:**
- Create: `crates/notime-core/Cargo.toml`
- Create: `crates/notime-core/src/lib.rs`
- Create: `crates/notime-core/src/types.rs`
- Create: `crates/notime-core/src/error.rs`
- Test: `crates/notime-core/tests/types_test.rs`

- [ ] **Step 1: Create core crate manifest**

Create `crates/notime-core/Cargo.toml`:

```toml
[package]
name = "notime-core"
version = "0.1.0"
edition.workspace = true
license.workspace = true

[dependencies]
chrono = { version = "0.4", features = ["serde"] }
reqwest = { version = "0.12", features = ["json"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }

[dev-dependencies]
wiremock = "0.6"
```

- [ ] **Step 2: Define module exports**

Create `crates/notime-core/src/lib.rs`:

```rust
pub mod client;
pub mod assistant;
pub mod error;
pub mod mutation;
pub mod summary;
pub mod types;

pub use error::{NoTimeError, Result};
pub use types::*;
```

- [ ] **Step 3: Define error type**

Create `crates/notime-core/src/error.rs`:

```rust
pub type Result<T> = std::result::Result<T, NoTimeError>;

#[derive(Debug, thiserror::Error)]
pub enum NoTimeError {
    #[error("authentication failed")]
    AuthFailed,
    #[error("token expired")]
    TokenExpired,
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("server error: {0}")]
    Server(String),
    #[error(transparent)]
    Http(#[from] reqwest::Error),
    #[error(transparent)]
    Date(#[from] chrono::ParseError),
}
```

- [ ] **Step 4: Define shared API models**

Create `crates/notime-core/src/types.rs` using the NoTUIme field names and serde mappings for account, user props, tasks, projects, holidays, and time entries. Include:

```rust
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
    pub remember_me: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoginResponse {
    pub id_token: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Account {
    pub id: i64,
    pub login: String,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(rename = "imageUrl")]
    pub image_url: Option<String>,
    pub activated: bool,
    #[serde(rename = "langKey")]
    pub lang_key: String,
    pub authorities: Vec<String>,
    pub organizations: Vec<Organization>,
    #[serde(rename = "featureFlags")]
    pub feature_flags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Organization {
    pub id: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProps {
    pub id: i64,
    #[serde(rename = "showBalance")]
    pub show_balance: bool,
    pub balance: i64,
    #[serde(rename = "lockedDate")]
    pub locked_date: NaiveDate,
    #[serde(rename = "showPayroll")]
    pub show_payroll: bool,
}

impl UserProps {
    pub fn balance_hours(&self) -> f32 {
        self.balance as f32 / 3600.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Task {
    pub id: i64,
    pub name: String,
    pub disabled: bool,
    #[serde(rename = "projectId")]
    pub project_id: i64,
    pub rate: Option<f64>,
    #[serde(rename = "balancePercent")]
    pub balance_percent: i32,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TaskProject {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TaskWrapper {
    pub task: Task,
    pub project: Option<TaskProject>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct TimeEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    #[serde(default)]
    pub date: NaiveDate,
    #[serde(rename = "durationS")]
    #[serde(default)]
    pub duration_s: i64,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub rate: Option<f64>,
    #[serde(rename = "userId", skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    pub user_id: Option<i64>,
    #[serde(rename = "taskId")]
    #[serde(default)]
    pub task_id: i64,
}

impl TimeEntry {
    pub fn hours(&self) -> f32 {
        self.duration_s as f32 / 3600.0
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimeEntryItem {
    pub description: String,
    pub duration: i64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TimeEntryRequest {
    pub entries: Vec<TimeEntryItem>,
    pub task_id: i64,
    pub date: NaiveDate,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrganizationSettings {
    pub id: i64,
    pub default_workday_length_s: i64,
}
```

- [ ] **Step 5: Add type tests**

Create `crates/notime-core/tests/types_test.rs` with tests for `TimeEntry::hours`, `UserProps::balance_hours`, and camelCase serialization of `TimeEntryRequest`.

- [ ] **Step 6: Run tests**

Run:

```bash
cargo test -p notime-core types_test
```

Expected: all type tests pass.

- [ ] **Step 7: Commit**

Run:

```bash
git add crates/notime-core
git commit -m "feat(core): add NoTime domain types"
```

## Task 3: Add Summary And Mutation Services

**Files:**
- Create: `crates/notime-core/src/summary.rs`
- Create: `crates/notime-core/src/mutation.rs`
- Test: `crates/notime-core/tests/summary_test.rs`
- Test: `crates/notime-core/tests/mutation_test.rs`

- [ ] **Step 1: Implement summary helpers**

Create `summary.rs` with pure functions:

- `hours_for_date(entries, date) -> f32`
- `hours_for_range(entries, start, end) -> f32`
- `daily_totals(entries, start, end) -> Vec<DailyTotal>`
- `is_weekend(date) -> bool`
- `target_hours_for_workdays(start, end, holidays, daily_target) -> f32`

- [ ] **Step 2: Write summary tests**

Cover totals across multiple entries, weekends, holidays, and target calculation.

- [ ] **Step 3: Implement mutation helpers**

Create `mutation.rs` with pure functions:

- `build_create_request(existing_entries, date, task_id, hours, notes) -> Result<TimeEntryRequest>`
- `build_update_request(existing_entries, entry_id, hours, notes) -> Result<TimeEntryRequest>`
- `requires_notes(existing_entries, date, task_id, editing_id) -> bool`

The update helper must preserve all sibling entries for the same date and task.

- [ ] **Step 4: Write mutation tests**

Cover:

- Creating first entry for a date/task.
- Creating second entry preserves the first.
- Updating one entry preserves siblings.
- Zero or negative hours returns `NoTimeError::Validation`.
- Missing edited entry returns `NoTimeError::Validation`.

- [ ] **Step 5: Run tests**

Run:

```bash
cargo test -p notime-core summary_test mutation_test
```

Expected: all summary and mutation tests pass.

- [ ] **Step 6: Commit**

Run:

```bash
git add crates/notime-core
git commit -m "feat(core): add summary and entry mutation rules"
```

## Task 4: Add NoTime HTTP Client

**Files:**
- Create: `crates/notime-core/src/client.rs`
- Test: `crates/notime-core/tests/client_test.rs`

- [ ] **Step 1: Implement `NoTimeClient`**

Create a reqwest-backed client with:

- `new(endpoint: impl Into<String>, token: Option<String>)`
- `login(username, password)`
- `account()`
- `user_props()`
- `organization_settings()`
- `tasks(end_date)`
- `time_entries(start, end)`
- `holidays(start, end)`
- `save_entries(request)`
- `delete_entry(id)`

Use `Authorization: Bearer <token>` when a token exists.

- [ ] **Step 2: Add HTTP tests with wiremock**

Cover:

- Login success returns token.
- Login 401 returns `AuthFailed`.
- Authenticated GET includes bearer token.
- Save entries posts the exact `TimeEntryRequest` shape.
- Delete maps 204 to success.

- [ ] **Step 3: Run tests**

Run:

```bash
cargo test -p notime-core client_test
```

Expected: all client tests pass.

- [ ] **Step 4: Commit**

Run:

```bash
git add crates/notime-core
git commit -m "feat(core): add NoTime HTTP client"
```

## Task 5: Add OpenAI-Compatible Assistant Workflow

**Files:**
- Create: `crates/notime-core/src/assistant.rs`
- Test: `crates/notime-core/tests/assistant_test.rs`

- [ ] **Step 1: Define assistant configuration and actions**

Create `assistant.rs` with:

- `AssistantConfig { base_url, api_key, model, send_names }`
- `AssistantRequestContext { today, selected_date, week_start, week_end, projects, entries }`
- `AssistantAction::CreateEntry { date, task_id, hours, notes }`
- `AssistantAction::UpdateEntry { entry_id, hours, notes }`
- `AssistantAction::DeleteEntry { entry_id }`
- `AssistantAction::QueryResult { message }`
- `AssistantAction::ClarifyTask { prompt, task_ids }`
- `AssistantReply { message, actions }`

Do not add a deterministic natural-language parser. User text goes to the configured OpenAI-compatible API.

- [ ] **Step 2: Build prompt and tool schema**

Implement prompt construction that includes:

- Today, selected date, and current week.
- Projects/tasks, either named or anonymized according to `send_names`.
- Recent entries with IDs, dates, task IDs, hours, and notes.
- Tool instructions that require create/update/delete/query/clarify actions.

Expose the tool schema as JSON for an OpenAI-compatible chat completions request.

- [ ] **Step 3: Implement chat client**

Implement an `OpenAiCompatibleAssistantClient` that posts to:

```text
{base_url}/v1/chat/completions
```

Request shape:

- `model`
- `messages`
- `tools`
- `tool_choice: "auto"`

Use `Authorization: Bearer <api_key>`.

- [ ] **Step 4: Implement response handling**

Parse assistant message text and tool calls into `AssistantReply`. If a response has no tool call but contains a plain answer, return `AssistantAction::QueryResult`.

- [ ] **Step 5: Add assistant tests**

Create tests that cover:

- Prompt includes current dates and entries.
- Anonymized mode excludes project/task names.
- OpenAI-compatible request sends bearer auth and model.
- Tool call response maps to `AssistantAction::CreateEntry`.
- No parser exists for plain text commands; plain user messages are only sent to the chat API.

- [ ] **Step 6: Run tests**

Run:

```bash
cargo test -p notime-core assistant_test
```

Expected: all assistant tests pass.

- [ ] **Step 7: Commit**

Run:

```bash
git add crates/notime-core
git commit -m "feat(core): add OpenAI-compatible assistant workflow"
```

## Task 6: Add Swift Binding Crate

**Files:**
- Create: `crates/notime-uniffi/Cargo.toml`
- Create: `crates/notime-uniffi/src/lib.rs`
- Create: `crates/notime-uniffi/src/notime.udl`

- [ ] **Step 1: Add UniFFI wrapper crate**

Create a `cdylib`/`staticlib` crate that depends on `notime-core` and exposes a narrow Swift-facing API:

- `login(endpoint, username, password) -> LoginResult`
- `fetch_dashboard(endpoint, token, start, end) -> DashboardSnapshot`
- `create_entry(endpoint, token, snapshot_entries, date, task_id, hours, notes) -> SaveResult`
- `update_entry(endpoint, token, snapshot_entries, entry_id, hours, notes) -> SaveResult`
- `delete_entry(endpoint, token, entry_id) -> DeleteResult`
- `send_assistant_message(endpoint, token, assistant_base_url, assistant_api_key, assistant_model, send_names, message, context) -> AssistantReply`

- [ ] **Step 2: Generate Swift bindings**

Run:

```bash
cargo test -p notime-uniffi
cargo run -p uniffi-bindgen -- generate crates/notime-uniffi/src/notime.udl --language swift --out-dir apps/macos-bar/Sources/NoTimeCoreGenerated
```

Expected: Swift binding files are generated under the macOS app source tree.

- [ ] **Step 3: Commit**

Run:

```bash
git add crates/notime-uniffi apps/macos-bar/Sources/NoTimeCoreGenerated
git commit -m "feat(bindings): add Swift bridge for NoTime core and assistant"
```

## Task 7: Scaffold macOS Menu Bar App

**Files:**
- Create: `apps/macos-bar/Package.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/main.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/AppDelegate.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/StatusItemController.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/PanelRootView.swift`

- [ ] **Step 1: Create Swift package**

Create a Swift executable package for a macOS 14+ app shell.

- [ ] **Step 2: Create status item controller**

Implement an `NSStatusItem` with variable length title text. Clicking the item toggles a SwiftUI-hosted floating panel.

- [ ] **Step 3: Create sample-data panel**

Render a SwiftUI panel with:

- Focused chat input with placeholder `Log time or ask about your week`
- Context text: `Today 0.0h · Updated just now`
- Send button
- Refresh and Settings buttons

- [ ] **Step 4: Run macOS app**

Run on macOS:

```bash
cd apps/macos-bar
swift run NoTimeBarApp
```

Expected: a menu bar item appears and toggles the panel.

- [ ] **Step 5: Commit**

Run:

```bash
git add apps/macos-bar
git commit -m "feat(macos): add chat-first menu bar app shell"
```

## Task 8: Connect macOS Login, Refresh, And Assistant Actions

**Files:**
- Create: `apps/macos-bar/Sources/NoTimeBarApp/NoTimeStore.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/KeychainTokenStore.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/LoginView.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/TodayView.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/ChatCommandView.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/ConfirmationView.swift`
- Create: `apps/macos-bar/Sources/NoTimeBarApp/AssistantSettingsView.swift`
- Test: `apps/macos-bar/Tests/NoTimeBarAppTests/NoTimeStoreTests.swift`

- [ ] **Step 1: Add `NoTimeStore`**

Create a `@MainActor @Observable` store with state:

- endpoint
- token presence
- loading/error
- account display name
- today total
- week total
- entries
- projects/tasks
- assistant base URL
- assistant model
- assistant key presence
- pending assistant action confirmation

- [ ] **Step 2: Add Keychain token store**

Persist the JWT in macOS Keychain using service `fi.notime.notimebar` and account `jwt`.

- [ ] **Step 3: Add login view**

Render endpoint, username, password, and sign-in action. Store token after successful Rust core login.

- [ ] **Step 4: Add chat command and compact today views**

Render a focused chat input plus a compact today context strip. Keep detailed stats out of the MVP panel.

- [ ] **Step 5: Add assistant settings**

Render base URL, model, API key, and a `Send project/task names` privacy toggle. Default base URL is `https://api.openai.com`.

- [ ] **Step 6: Wire assistant actions through Rust core**

Use the generated Swift bindings so chat messages call the OpenAI-compatible assistant. Render returned actions as inline confirmations before create/update/delete calls.

- [ ] **Step 7: Add Swift store tests with fake service**

Test successful login state, refresh state, assistant message state, pending create confirmation, save success, and save failure.

- [ ] **Step 8: Run tests**

Run on macOS:

```bash
cd apps/macos-bar
swift test
```

Expected: Swift tests pass.

- [ ] **Step 9: Commit**

Run:

```bash
git add apps/macos-bar
git commit -m "feat(macos): connect login refresh and assistant actions"
```

## Task 9: Mobile Follow-Up Plan

**Files:**
- Create: `docs/superpowers/plans/2026-05-29-notimebar-mobile-mvp.md`

- [ ] **Step 1: Write a separate Flutter plan**

Create the mobile plan only after the Rust core and Swift binding surface are stable. The plan must cover:

- Flutter app creation.
- `flutter_rust_bridge` integration.
- Android first smoke test.
- iOS compile check.
- Login, today screen, compact chat input, assistant settings, and confirmed add entry.

- [ ] **Step 2: Commit**

Run:

```bash
git add docs/superpowers/plans
git commit -m "docs: add mobile mvp follow-up plan"
```

## Final Verification

Run:

```bash
cargo test
cd apps/macos-bar && swift test
```

Expected:

- Rust core tests pass.
- Swift macOS tests pass on macOS.
- Manual macOS launch shows a status item, compact chat panel, login flow, refresh, assistant settings, and confirmed create/update/delete actions from an OpenAI-compatible API.
