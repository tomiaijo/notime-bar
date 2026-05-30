import NoTimeBarCore
import SwiftUI

struct PanelRootView: View {
    @Bindable var store: NoTimeStore

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            if self.store.isAuthenticated {
                self.authenticatedContent
            } else {
                LoginView(store: self.store)
            }
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 12)
        .frame(width: CGFloat(NoTimeMenuLayout.contentWidth), alignment: .leading)
        .fixedSize(horizontal: false, vertical: true)
    }

    private var authenticatedContent: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text(self.store.accountName.isEmpty ? "NoTime" : self.store.accountName)
                    .font(.headline)
                Spacer()
                TodayView(store: self.store)
            }

            ChatCommandView(store: self.store)

            if let pendingAction = self.store.pendingAction {
                ConfirmationView(store: self.store, action: pendingAction)
            } else if !self.store.assistantMessage.isEmpty {
                Text(self.store.assistantMessage)
                    .font(.callout)
                    .foregroundStyle(.secondary)
                    .lineLimit(3)
            }

            if let error = self.store.errorMessage {
                Text(error)
                    .font(.footnote)
                    .foregroundStyle(.red)
                    .lineLimit(2)
            }
        }
    }
}
