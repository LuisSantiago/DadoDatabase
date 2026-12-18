# Privacy policy

DadoDatabase does not include telemetry or advertising. Desktop database and SSH traffic goes to the servers configured by the user; SQL history and preferences are stored locally. Saved passwords use the OS credential store. The optional update checker contacts the public Dado release catalogue and may run on startup when enabled. Voluntary feedback is sent only after submission, with the metadata disclosed in that form. The sponsor and developer links open the browser only at the user’s request. Windows installation may download Microsoft's WebView2 runtime if missing. Those services have their own privacy policies.

The public browser demo uses an in-memory sample SQLite database with fictional data. It does not connect to external databases, accept real connection credentials or persist the sample across reloads. GitHub Pages serves the static application and may log ordinary site requests. Do not enter private data in the demo or public issues.

## Update checks

The app checks the public Dado application release catalogue via HTTPS. The request sends no note, vault, database, device identifier, or account data; the server can see ordinary connection metadata such as an IP address. Version and platform matching happens locally. Update downloads open the official application release in the browser only after the user chooses Download. Feedback remains voluntary.

The optional startup welcome panel displays non-profit, no-telemetry and free-software commitments, a locally selected usage tip and the update result. Its logo is bundled with the application; no request is made to load it at startup. The “Show on startup” setting is stored locally, can be restored in Settings or Help, and does not disable automatic checks by itself. Checks can be switched off separately. An unsuccessful or incomplete check is shown as unavailable rather than up to date.
