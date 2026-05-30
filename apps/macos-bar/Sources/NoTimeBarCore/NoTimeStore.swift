import Foundation

#if canImport(Observation)
import Observation
#endif

public struct EntrySummary: Identifiable, Equatable, Sendable {
    public let id: Int64
    public let date: String
    public let taskName: String
    public let hours: Double
    public let notes: String

    public init(id: Int64, date: String, taskName: String, hours: Double, notes: String) {
        self.id = id
        self.date = date
        self.taskName = taskName
        self.hours = hours
        self.notes = notes
    }
}

public struct PendingAssistantAction: Equatable, Sendable {
    public enum Kind: Equatable, Sendable {
        case create(date: String, taskID: Int64, hours: Double, notes: String?)
        case update(entryID: Int64, hours: Double?, notes: String?)
        case delete(entryID: Int64)
    }

    public let message: String
    public let kind: Kind

    public init(message: String, kind: Kind) {
        self.message = message
        self.kind = kind
    }
}

public protocol TokenStoring: Sendable {
    func loadToken() throws -> String?
    func saveToken(_ token: String) throws
    func clearToken() throws
}

public protocol NoTimeCoreServicing: Sendable {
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

public struct DashboardSnapshot: Equatable, Sendable {
    public let accountName: String
    public let todayHours: Double
    public let weekHours: Double
    public let entries: [EntrySummary]

    public init(accountName: String, todayHours: Double, weekHours: Double, entries: [EntrySummary]) {
        self.accountName = accountName
        self.todayHours = todayHours
        self.weekHours = weekHours
        self.entries = entries
    }
}

public struct AssistantServiceReply: Equatable, Sendable {
    public let message: String
    public let pendingAction: PendingAssistantAction?

    public init(message: String, pendingAction: PendingAssistantAction?) {
        self.message = message
        self.pendingAction = pendingAction
    }
}

public enum NoTimeMenuLayout {
    public static let contentWidth = 420.0
}

#if canImport(Observation)
@Observable
#endif
@MainActor
public final class NoTimeStore {
    public var endpoint = "https://app.notime.fi"
    public var assistantBaseURL = "https://api.openai.com"
    public var assistantModel = "gpt-4.1-mini"
    public var assistantAPIKey = ""
    public var sendProjectTaskNames = true
    public var accountName = ""
    public var chatInput = ""
    public var assistantMessage = ""
    public var errorMessage: String?
    public var isLoading = false
    public var todayHours = 0.0
    public var weekHours = 0.0
    public var entries: [EntrySummary] = []
    public var pendingAction: PendingAssistantAction?
    public var onMenuBarTitleChanged: (@MainActor @Sendable (String) -> Void)?

    private let tokenStore: TokenStoring
    private let service: NoTimeCoreServicing
    private var token: String?

    public init(tokenStore: TokenStoring, service: NoTimeCoreServicing) {
        self.tokenStore = tokenStore
        self.service = service
    }

    public var isAuthenticated: Bool {
        self.token != nil
    }

    public var menuBarTitle: String {
        if self.todayHours > 0 {
            return String(format: "%.1fh", self.todayHours)
        }
        return "NoTime"
    }

    public func bootstrap() async {
        do {
            self.token = try self.tokenStore.loadToken()
            if self.token != nil {
                await self.refresh()
            }
        } catch {
            self.errorMessage = error.localizedDescription
        }
    }

    public func login(username: String, password: String) async {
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

    public func refresh() async {
        guard let token else { return }
        await self.perform {
            let snapshot = try await self.service.refresh(endpoint: self.endpoint, token: token)
            self.apply(snapshot)
        }
    }

    public func sendChatMessage() async {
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

    public func confirmPendingAction() async {
        guard let token, let pendingAction else { return }
        await self.perform {
            try await self.service.confirm(pendingAction, endpoint: self.endpoint, token: token)
            self.pendingAction = nil
            await self.refresh()
        }
    }

    public func cancelPendingAction() {
        self.pendingAction = nil
    }

    public func logout() {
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

public struct PreviewNoTimeCoreService: NoTimeCoreServicing {
    public init() {}

    public func login(endpoint: String, username: String, password: String) async throws -> String {
        _ = endpoint
        _ = username
        _ = password
        return "preview-token"
    }

    public func refresh(endpoint: String, token: String) async throws -> DashboardSnapshot {
        _ = endpoint
        _ = token
        return DashboardSnapshot(accountName: "Preview", todayHours: 0, weekHours: 0, entries: [])
    }

    public func sendAssistantMessage(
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

    public func confirm(_ action: PendingAssistantAction, endpoint: String, token: String) async throws {
        _ = action
        _ = endpoint
        _ = token
    }
}
