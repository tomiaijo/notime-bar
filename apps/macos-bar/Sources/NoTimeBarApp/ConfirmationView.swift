import NoTimeBarCore
import SwiftUI

struct ConfirmationView: View {
    @Bindable var store: NoTimeStore
    let action: PendingAssistantAction

    var body: some View {
        HStack(alignment: .center, spacing: 12) {
            VStack(alignment: .leading, spacing: 4) {
                Text(self.action.message)
                    .font(.callout.weight(.medium))
                Text(self.detail)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    .lineLimit(2)
            }
            Spacer()
            Button("Cancel") {
                self.store.cancelPendingAction()
            }
            Button("Confirm") {
                Task { await self.store.confirmPendingAction() }
            }
            .keyboardShortcut(.defaultAction)
        }
        .padding(10)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(.blue.opacity(0.10)))
    }

    private var detail: String {
        switch self.action.kind {
        case let .create(date, taskID, hours, notes):
            return "Create \(hours)h on task \(taskID) for \(date)\(notes.map { " · \($0)" } ?? "")"
        case let .update(entryID, hours, notes):
            let hoursText = hours.map { "\($0)h" } ?? "same hours"
            let notesText = notes.map { " · \($0)" } ?? ""
            return "Update entry \(entryID): \(hoursText)\(notesText)"
        case let .delete(entryID):
            return "Delete entry \(entryID)"
        }
    }
}
