# NoTimeBar Hybrid Design

## Overview

NoTimeBar is a cross-surface client for NoTime. It should feel like a native, fast macOS menu bar utility while also supporting first-class iOS and Android mobile apps.

The project will use a shared Rust core for NoTime behavior and platform-specific shells for the UI:

- Swift/AppKit/SwiftUI for the macOS menu bar app.
- Flutter for iOS and Android.
- Rust for the NoTime API client, domain models, summary logic, entry mutation rules, and OpenAI-compatible assistant workflow.

This design treats the existing NoTUIme Rust TUI as the behavioral reference. The TUI's UI code is not reused directly, but its API shapes and important save semantics are carried into the shared core.

## Goals

- Show useful time-tracking state in the macOS menu bar at a glance.
- Make data input primarily chat-driven from a global shortcut or menu bar click.
- Add, edit, and delete time entries without opening the NoTime web app.
- Preserve NoTime's existing multiple-entry semantics: saving a date and task overwrites that whole slot, so edits must preserve sibling entries.
- Share business logic across macOS, iOS, and Android.
- Keep credential storage platform-native.
- Ship a chat assistant in the first useful release.

## Non-Goals For The First Release

- Full parity with NoTUIme's week, day, month, bulk entry, debug, and settings surfaces.
- Cross-platform shared UI between macOS and mobile.
- Offline mutation queue with conflict replay.
- Android desktop, Windows, Linux, or web support.
- Background always-on mobile sync beyond platform-safe refresh and notifications.

## Product Shape

### macOS Menu Bar App

The macOS app should follow the CodexBar-style pattern for the status item, but the primary UI is a compact SwiftUI-hosted chat command panel anchored below the menu bar item or opened by a global shortcut. It should feel closer to the ChatGPT compact bar than a stats dashboard. A small native menu can still handle fallback actions such as settings and quit if the panel cannot open.

First release surface:

- Menu bar text/icon: today's logged hours, for example `4.5h`, with target optional in settings.
- Global shortcut opens a focused chat command bar.
- Chat input accepts natural language entry creation, update, delete, and query requests.
- Assistant responses produce structured actions only; the app never mutates NoTime from free text.
- Create, update, and delete actions require an explicit inline confirmation before calling NoTime.
- Ambiguous project/task requests show inline clarification choices from the current NoTime task list.
- Minimal context strip: account, last refresh, today total, and sync/error state.
- Actions: refresh, settings, logout, quit.

Later macOS surfaces:

- Bulk entry.
- Expanded stats/details view.
- Notifications for missing workday hours.
- Launch at login and optional global shortcut.

### Mobile App

The mobile app should be a real mobile experience, not a direct port of the menu bar panel.

First mobile release surface targets Android and iOS from one Flutter project. Android gets the first device smoke test because Android support is the reason for using Flutter; iOS should still compile and keep matching screens from the start.

First mobile release surface:

- Compact chat input for adding, editing, deleting, and querying entries.
- Inline confirmations for assistant actions.
- Today screen with total hours and entry list as context.
- Assistant settings for base URL, model, API key, and privacy mode.
- Settings/login/logout.

Later mobile surfaces:

- Manual entry form fallback.
- Week summary screen.
- Bulk entry/date range entry.
- Widgets and reminders.
- Offline read cache, then optional offline write queue.

## Architecture

```text
crates/
  notime-core/
    NoTime HTTP client
    domain models
    date/hour summaries
    entry mutation service
    OpenAI-compatible assistant client
    assistant action schema and executor
    cache interfaces

  notime-uniffi/
    Swift bindings generated from notime-core

  notime-flutter-bridge/
    Flutter bindings generated with flutter_rust_bridge

apps/
  macos-bar/
    Swift/AppKit status item shell
    SwiftUI menu/panel views
    Keychain token storage
    macOS settings and launch-at-login

  mobile/
    Flutter iOS/Android app
    mobile navigation and screens
    secure storage integration
```

### Shared Rust Core

Responsibilities:

- Define NoTime models: account, organization settings, user props, project, task, time entry, holiday.
- Implement the NoTime API client:
  - `POST /api/authenticate`
  - `GET /api/account`
  - `GET /api/user-props`
  - `GET /api/organization-settings`
  - `GET /api/query/alltasks?end=YYYY-MM-DD`
  - `GET /api/time-entries?start=YYYY-MM-DD&end=YYYY-MM-DD`
  - `GET /api/query/holidays?start=YYYY-MM-DD&end=YYYY-MM-DD`
  - `POST /api/time-entries`
  - `DELETE /api/time-entries/{id}`
- Provide entry mutation operations:
  - Create entry while preserving existing entries for the same date and task.
  - Edit one entry while preserving siblings.
  - Delete one entry.
  - Validate required fields and positive duration.
- Provide summary operations:
  - Today total.
  - Week total.
  - Daily totals for a date range.
  - Target progress using organization default workday length when available.
  - Weekend and holiday classification.
- Provide an OpenAI-compatible chat client:
  - Configurable base URL.
  - Configurable API key.
  - Configurable model.
  - Structured tool/action response support.
  - No alternate provider abstraction in the first release.
- Define assistant actions:
  - Create entry.
  - Update entry.
  - Delete entry.
  - Query result.
  - Request project/task clarification.

The core does not own long-term credential storage. Callers pass a token or login credentials into core APIs.

### macOS Swift App

Responsibilities:

- Native menu bar integration with `NSStatusItem`.
- Rich menu or panel UI using SwiftUI hosted inside AppKit.
- Token storage in Keychain.
- Settings, notifications, launch-at-login, and quit behavior.
- Periodic refresh and user-triggered refresh.
- Mapping Swift UI state to Rust core calls.

The macOS app may keep a Swift `Observable` store for UI state, but all domain transformations should go through the Rust core unless they are purely presentational.

### Flutter Mobile App

Responsibilities:

- iOS and Android app shell, navigation, and screens.
- Touch-first add/edit/delete flows.
- Secure token storage using platform storage.
- Calling the Rust core through `flutter_rust_bridge`.
- Mobile-specific lifecycle handling and refresh behavior.

The Flutter app should avoid reimplementing NoTime semantics in Dart. Dart view models can format and adapt data for screens, but mutation and summary rules live in Rust.

## Data Flow

### Login

1. Platform UI collects endpoint, username, and password.
2. Platform calls Rust core login API.
3. Rust core returns a JWT token and account validation result.
4. Platform stores the token in Keychain or mobile secure storage.
5. Platform passes the token to subsequent Rust core API calls.

### Refresh

1. Platform UI requests current view period.
2. Rust core fetches account, user props, organization settings, tasks, entries, and holidays.
3. Rust core returns a typed snapshot.
4. Platform store updates UI state.
5. Platform writes lightweight cache if enabled for that release.

### Save Entry

1. Platform UI sends date, task ID, hours, notes, and optional entry ID to Rust core.
2. Rust core fetches or uses known entries for the date and task.
3. Rust core constructs the full `TimeEntryRequest.entries` list.
4. Rust core posts to `/api/time-entries`.
5. Platform refreshes the affected date range and balance.

This rule is mandatory because the NoTime save endpoint overwrites all entries for a date and task.

### Delete Entry

1. Platform confirms deletion.
2. Rust core calls `DELETE /api/time-entries/{id}`.
3. Platform removes the entry optimistically or refreshes the current range.
4. Platform refreshes balance.

## Chat Assistant And Data Input

Chat is the primary data input surface for the first release. There is no deterministic natural-language parser layer. Every natural-language command is sent to the configured OpenAI-compatible API, and the app acts only on structured assistant actions returned by the model.

The assistant is split into:

- Shared Rust OpenAI-compatible chat client.
- Shared Rust action schema and action execution.
- Platform-specific chat UI.
- Model configuration stored by platform: base URL, API key, and model.
- Rust owns the assistant action schema, prompt construction, OpenAI-compatible request/response handling, and action executor from the beginning.

Initial assistant scope:

- "Log 2h to task X today with notes Y."
- "What did I log today?"
- "Change entry 123 to 1.5h."
- "Delete entry 123" with confirmation.

The assistant can request clarification rather than guessing. For example, if "design" maps to multiple tasks, it returns a task-clarification action and the platform UI renders selectable choices.

Prompt context should include the current date, account/task context, recent entries, current week range, and tool instructions. Because the first release intentionally supports only an OpenAI-compatible API, privacy controls are simple: settings choose whether project/task names are sent as-is or anonymized before the request.

## Cache Strategy

First release:

- Read-through memory cache for current session.
- No persisted cache unless required to keep the first macOS panel usable between refreshes.

Later:

- SQLite cache for tasks, entries, user props, and holidays.
- Pending mutation queue.
- Conflict handling for offline writes.

The first release should prefer correctness over offline ambition.

## Error Handling

- Authentication failures clear platform-stored token and show login.
- Network failures keep the last successful snapshot visible when available.
- Save failures show an error and do not mutate persisted cache.
- Token storage failures are platform errors, not Rust core errors.
- Date parsing, duration validation, and missing project/task are surfaced as typed validation errors.
- Rust errors crossing FFI boundaries must be stable, typed, and user-displayable.

## Testing

### Rust Core

- API client tests with mocked HTTP responses.
- Entry mutation tests covering create/edit/delete with sibling preservation.
- Summary tests for daily totals, week totals, holidays, weekends, and org target hours.
- OpenAI-compatible chat request/response tests.
- Assistant action execution tests.
- FFI boundary smoke tests for Swift and Flutter bindings.

### macOS App

- Swift store tests with fake Rust core service.
- Snapshot or view tests for major panel states where practical.
- Manual verification for status item behavior, popover positioning, Keychain, launch-at-login, and quit.

### Flutter Mobile

- Widget tests for today context, chat input, confirmations, assistant settings, and login screens.
- Integration tests with fake bridge responses.
- Platform smoke tests for secure storage and login lifecycle.

## Build Order

1. Rust workspace and `notime-core` models.
2. Mock-tested NoTime API client.
3. Entry mutation and summary services.
4. OpenAI-compatible assistant client, prompt builder, and action executor.
5. UniFFI Swift bindings.
6. Minimal macOS menu bar app with login, refresh, compact chat command bar, and action confirmations.
7. Flutter bridge.
8. Minimal mobile app with login, today screen, and chat-driven add entry.
9. Shared cache layer.
10. Polish, packaging, and release automation.

## Decisions For The First Implementation Plan

- Use a monorepo in this repository.
- Use a SwiftUI-hosted floating macOS panel anchored to `NSStatusItem`, not a pure `NSMenu`, for the primary interactive UI.
- Build the Flutter mobile app for Android and iOS from the start, with Android smoke-tested first.
- Include live OpenAI-compatible chat calls in the macOS MVP.
- Do not implement deterministic natural-language parsing.
- Do not implement multiple named LLM provider integrations; use one OpenAI-compatible API configuration instead.
- Keep credential persistence in platform code, never in Rust core.
