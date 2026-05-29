import NoTimeBarCore
import SwiftUI

struct TodayView: View {
    @Bindable var store: NoTimeStore

    var body: some View {
        HStack(spacing: 8) {
            Text(String(format: "Today %.1fh", self.store.todayHours))
            Text("·")
                .foregroundStyle(.tertiary)
            Text(String(format: "Week %.1fh", self.store.weekHours))
            if self.store.isLoading {
                ProgressView()
                    .controlSize(.small)
            }
        }
        .font(.footnote)
        .foregroundStyle(.secondary)
    }
}
