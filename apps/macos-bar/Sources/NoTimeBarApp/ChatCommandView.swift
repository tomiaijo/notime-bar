import NoTimeBarCore
import SwiftUI

struct ChatCommandView: View {
    @Bindable var store: NoTimeStore
    @FocusState private var focused: Bool

    var body: some View {
        HStack(spacing: 10) {
            TextField("Log time or ask about your week", text: self.$store.chatInput, axis: .vertical)
                .textFieldStyle(.plain)
                .font(.body)
                .focused(self.$focused)
                .lineLimit(1...2)
                .onSubmit {
                    Task { await self.store.sendChatMessage() }
                }
            Button {
                Task { await self.store.sendChatMessage() }
            } label: {
                Image(systemName: "arrow.up.circle.fill")
                    .imageScale(.large)
            }
            .buttonStyle(.plain)
            .keyboardShortcut(.defaultAction)
            .disabled(self.store.chatInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 10)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(.black.opacity(0.08)))
        .onAppear {
            self.focused = true
        }
    }
}
