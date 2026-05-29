import NoTimeBarCore
import SwiftUI

struct ChatCommandView: View {
    @Bindable var store: NoTimeStore
    @FocusState private var focused: Bool

    var body: some View {
        HStack(spacing: 10) {
            TextField("Log time or ask about your week", text: self.$store.chatInput, axis: .vertical)
                .textFieldStyle(.plain)
                .font(.title3)
                .focused(self.$focused)
                .lineLimit(1...3)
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
        .padding(.horizontal, 14)
        .padding(.vertical, 12)
        .background(
            RoundedRectangle(cornerRadius: 18, style: .continuous)
                .fill(.black.opacity(0.08)))
        .onAppear {
            self.focused = true
        }
    }
}
