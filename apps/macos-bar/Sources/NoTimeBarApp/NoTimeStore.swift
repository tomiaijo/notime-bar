import Foundation
import Observation

struct EntrySummary: Identifiable, Equatable {
    let id: Int64
    let date: String
    let taskName: String
    let hours: Double
    let notes: String
}

struct PendingAssistantAction: Equatable {
    enum Kind: Equatable {
        case create(date: String, taskID: Int64, hours: Double, notes: String?)
        case update(entryID: Int64, hours: Double?, notes: String?)
        case delete(entryID: Int64)
    }

    let message: String
    let kind: Kind
}

protocol TokenStoring {
    func loadToken() throws -> String?
    func saveToken(_ token: String) throws
    func clearToken() throws
}

protocol NoTimeCoreServicing {
    func login(endpoint: String, username: String, password: String) async throws -> String
    func refresh(endpoint: String, token: String) async throws -> DashboardSnapshot
    func sendAssistantMessage(
        endpoint: String,
        token: String,
        assistantBaseURL: String,
        assistantAPIKey: String,
        assistantModel: String,
        sendNames: Bool,
        message: String) async throws -> AssistantServiceReply
    func confirm(_ action: PendingAssistantAction, endpoint: String, token: String) async throws
}

struct DashboardSnapshot: Equatable {
    let accountName: String
    let todayHours: Double
    let weekHours: Double
    let entries: [EntrySummary]
}

struct AssistantServiceReply: Equatable {
    let message: String
    let pendingAction: PendingAssistantAction?
}

@MainActor
@Observable
final class NoTimeStore {
    var endpoint = "https://app.notime.fi"
    var assistantBaseURL = "https://api.openai.com"
    var assistantModel = "gpt-4.1-mini"
    var assistantAPIKey = ""
    var sendProjectTaskNames = true
    var accountName = ""
    var chatInput = ""
    var assistantMessage = ""
    var errorMessage: String?
    var isLoading = false
    var todayHours = 0.0
    var weekHours = 0.0
    var entries: [EntrySummary] = []
    var pendingAction: PendingAssistantAction?
    var onMenuBarTitleChanged: ((String) -> Void)?

    private let tokenStore: TokenStoring
    private let service: NoTimeCoreServicing
    private var token: String?

    init(tokenStore: TokenStoring, service: NoTimeCoreServicing) {
        self.tokenStore = tokenStore
        self.service = service
    }

    var isAuthenticated: Bool {
        self.token != nil
    }

    var menuBarTitle: String {
        if self.todayHours > 0 {
            return String(format: "%.1fh", self.todayHours)
        }
        return "NoTime"
    }

    func bootstrap() async {
        do {
            self.token = try self.tokenStore.loadToken()
            if self.token != nil {
                await self.refresh()
            }
        } catch {
            self.errorMessage = error.localizedDescription
        }
    }

    func login(username: String, password: String) async {
        await self.perform {
            let token = try await self.service.login(
                endpoint: self.endpoint,
                username: username,
                password: password)
            try self.tokenStore.saveToken(token)
            self.token = token
            await self.refresh()
        }
    }

    func refresh() async {
        guard let token else { return }
        await self.perform {
            let snapshot = try await self.service.refresh(endpoint: self.endpoint, token: token)
            self.apply(snapshot)
        }
    }

    func sendChatMessage() async {
        let trimmed = self.chatInput.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty, let token else { return }
        self.chatInput = ""
        await self.perform {
            let reply = try await self.service.sendAssistantMessage(
                endpoint: self.endpoint,
                token: token,
                assistantBaseURL: self.assistantBaseURL,
                assistantAPIKey: self.assistantAPIKey,
                assistantModel: self.assistantModel,
                sendNames: self.sendProjectTaskNames,
                message: trimmed)
            self.assistantMessage = reply.message
            self.pendingAction = reply.pendingAction
        }
    }

    func confirmPendingAction() async {
        guard let token, let pendingAction else { return }
        await self.perform {
            try await self.service.confirm(pendingAction, endpoint: self.endpoint, token: token)
            self.pendingAction = nil
            await self.refresh()
        }
    }

    func cancelPendingAction() {
        self.pendingAction = nil
    }

    func logout() {
        do {
            try self.tokenStore.clearToken()
            self.token = nil
            self.entries = []
            self.todayHours = 0
            self.weekHours = 0
            self.accountName = ""
            self.onMenuBarTitleChanged?(self.menuBarTitle)
        } catch {
            self.errorMessage = error.localizedDescription
        }
    }

    private func perform(_ operation: () async throws -> Void) async {
        self.errorMessage = nil
        self.isLoading = true
        defer { self.isLoading = false }
        do {
            try await operation()
        } catch {
            self.errorMessage = error.localizedDescription
        }
    }

    private func apply(_ snapshot: DashboardSnapshot) {
        self.accountName = snapshot.accountName
        self.todayHours = snapshot.todayHours
        self.weekHours = snapshot.weekHours
        self.entries = snapshot.entries
        self.onMenuBarTitleChanged?(self.menuBarTitle)
    }
}

struct PreviewNoTimeCoreService: NoTimeCoreServicing {
    func login(endpoint: String, username: String, password: String) async throws -> String {
        _ = endpoint
        _ = username
        _ = password
        return "preview-token"
    }

    func refresh(endpoint: String, token: String) async throws -> DashboardSnapshot {
        _ = endpoint
        _ = token
        return DashboardSnapshot(
            accountName: "Preview",
            todayHours: 0,
            weekHours: 0,
            entries: [])
    }

    func sendAssistantMessage(
        endpoint: String,
        token: String,
        assistantBaseURL: String,
        assistantAPIKey: String,
        assistantModel: String,
        sendNames: Bool,
        message: String) async throws -> AssistantServiceReply
    {
        _ = endpoint
        _ = token
        _ = assistantBaseURL
        _ = assistantAPIKey
        _ = assistantModel
        _ = sendNames
        return AssistantServiceReply(
            message: "Ready to create an entry for: \(message)",
            pendingAction: PendingAssistantAction(
                message: "Create entry from assistant response?",
                kind: .create(date: "2026-05-29", taskID: 0, hours: 1, notes: message)))
    }

    func confirm(_ action: PendingAssistantAction, endpoint: String, token: String) async throws {
        _ = action
        _ = endpoint
        _ = token
    }
}
