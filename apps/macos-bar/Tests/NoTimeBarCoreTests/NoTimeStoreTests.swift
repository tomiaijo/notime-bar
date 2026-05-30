import NoTimeBarCore
import XCTest

@MainActor
final class NoTimeStoreTests: XCTestCase, @unchecked Sendable {
    func testLoginStoresTokenAndRefreshesSnapshot() async {
        let tokenStore = MemoryTokenStore()
        let service = FakeNoTimeCoreService()
        let store = NoTimeStore(tokenStore: tokenStore, service: service)

        await store.login(username: "user", password: "pass")

        XCTAssertTrue(store.isAuthenticated)
        XCTAssertEqual(tokenStore.token, "token")
        XCTAssertEqual(store.todayHours, 2.5)
    }

    func testAssistantReplyCreatesPendingConfirmation() async {
        let tokenStore = MemoryTokenStore(token: "token")
        let service = FakeNoTimeCoreService()
        let store = NoTimeStore(tokenStore: tokenStore, service: service)
        await store.bootstrap()

        store.chatInput = "log time"
        await store.sendChatMessage()

        XCTAssertEqual(store.pendingAction?.message, "Confirm create?")
    }

    func testMenuLayoutUsesCompactMenuWidth() async {
        XCTAssertEqual(NoTimeMenuLayout.contentWidth, 420)
    }
}

final class MemoryTokenStore: TokenStoring, @unchecked Sendable {
    var token: String?

    init(token: String? = nil) {
        self.token = token
    }

    func loadToken() throws -> String? {
        self.token
    }

    func saveToken(_ token: String) throws {
        self.token = token
    }

    func clearToken() throws {
        self.token = nil
    }
}

struct FakeNoTimeCoreService: NoTimeCoreServicing {
    func login(endpoint: String, username: String, password: String) async throws -> String {
        _ = endpoint
        _ = username
        _ = password
        return "token"
    }

    func refresh(endpoint: String, token: String) async throws -> DashboardSnapshot {
        _ = endpoint
        _ = token
        return DashboardSnapshot(accountName: "Test", todayHours: 2.5, weekHours: 10, entries: [])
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
        _ = message
        return AssistantServiceReply(
            message: "Confirm create?",
            pendingAction: PendingAssistantAction(
                message: "Confirm create?",
                kind: .create(date: "2026-05-29", taskID: 42, hours: 1, notes: nil)))
    }

    func confirm(_ action: PendingAssistantAction, endpoint: String, token: String) async throws {
        _ = action
        _ = endpoint
        _ = token
    }
}
