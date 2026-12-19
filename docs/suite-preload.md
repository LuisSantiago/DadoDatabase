# Dado Suite welcome panel

All three desktop apps use a white startup dialog in both workspace themes. Its order is the same: title, app name and installed version next to the locally bundled studio logo; the three privacy commitments; a rotating app-specific tip; update status and progress; and the startup preference and action buttons.

| Token | Shared value |
| --- | --- |
| Dialog width | Up to 492 px, with viewport margins |
| Background | White, independent of the workspace theme |
| Corner radius | 17 px |
| Accent and hover | App-specific: coral for DadoDatabase, blue for DadoNotes, green for DadoPass |
| Start-up check | Show pending state for at least 1.5 s; stop waiting at 2 s |
| Manual/background check | Separate 6.5 s deadline |

`Show on startup` defaults to on and persists locally. A hidden welcome panel must stay hidden at later launches until the preference is re-enabled in Help or Settings. If checked, show **Download** and **Skip this version** for a compatible newer release, or **Continue** when none is offered. Download opens the official release asset only after an explicit click. Skipping remembers that version; no update installs automatically. An unavailable catalogue does not mean the app is up to date.

Use native dialog focus and Escape handling. Closing an update dialog must preserve the Help view underneath. Never let a late response reopen a welcome or manual dialog the user dismissed. Support right-to-left labels and prefer reduced motion. The logo, tips and translated copy are bundled locally.
