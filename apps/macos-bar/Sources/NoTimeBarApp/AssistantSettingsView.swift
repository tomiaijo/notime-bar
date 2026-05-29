import NoTimeBarCore
import SwiftUI

struct AssistantSettingsView: View {
    @Bindable var store: NoTimeStore

    var body: some View {
        Form {
            TextField("Base URL", text: self.$store.assistantBaseURL)
            TextField("Model", text: self.$store.assistantModel)
            SecureField("API Key", text: self.$store.assistantAPIKey)
            Toggle("Send project and task names", isOn: self.$store.sendProjectTaskNames)
        }
        .formStyle(.grouped)
        .frame(width: 420)
        .padding()
    }
}
