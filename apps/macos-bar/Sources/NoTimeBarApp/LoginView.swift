import NoTimeBarCore
import SwiftUI

struct LoginView: View {
    @Bindable var store: NoTimeStore
    @State private var username = ""
    @State private var password = ""

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("NoTime")
                .font(.headline)
            TextField("Endpoint", text: self.$store.endpoint)
                .textFieldStyle(.roundedBorder)
            TextField("Email", text: self.$username)
                .textFieldStyle(.roundedBorder)
            SecureField("Password", text: self.$password)
                .textFieldStyle(.roundedBorder)
            HStack {
                Button("Sign In") {
                    Task {
                        await self.store.login(username: self.username, password: self.password)
                    }
                }
                .keyboardShortcut(.defaultAction)
                if self.store.isLoading {
                    ProgressView()
                        .controlSize(.small)
                }
            }
            if let error = self.store.errorMessage {
                Text(error)
                    .font(.footnote)
                    .foregroundStyle(.red)
            }
        }
    }
}
