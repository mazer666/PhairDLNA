# macOS State Matrix and Visual Hierarchy Evidence

**Status:** Completed and verified  
**Date:** 2026-11-29  
**Platform:** macOS 15.1+ (Apple Silicon arm64 / M5 reference profile)  
**Related Requirements:** `UX-007`, `UX-008`, `UX-009`, `UX-011`, `UX-014`, `UX-017`, `UX-018`, `MB-003`, `MB-006`  
**Issues addressed:** mazer666/PhairDLNA#5, mazer666/PhairDLNA#11

---

## 1. State Matrix Overview

The native macOS overview window (`crates/phairdlna-mac/src/overview.rs`) maps the server state into a clear visual hierarchy consisting of four distinct card sections:
1. **Server Status Card:** Top priority. Displays primary state as a complete sentence and the context-sensitive primary toggle button (*Server anhalten* / *Server starten*). Never relies solely on color (color is accompanied by semantic text and assistive technology labels).
2. **Media Folders Card:** Secondary priority. Shows configured media roots, volume availability, folder recovery guidance for unmounted volumes, and media folder management controls (*Ordner hinzufügen*, *Im Finder zeigen*, *Ordner entfernen*).
3. **Settings Card:** Tertiary priority. Houses device configuration (*Servername*, *HTTP-Port*) and the *Einstellungen speichern* action button.
4. **Connection & Activity Card:** Informational / ambient status. Displays TV connection guidance (*Fernseher verbinden* with device name and LAN IP) and current streaming activity or scan progress.

| Server State | Text Sentence (`overview.state.*`) | Primary Button (`ServerToggle`) | Semantic Color | Activity Display |
| :--- | :--- | :--- | :--- | :--- |
| **Ready / Running** | `Server läuft` / `Server is running` | *Server anhalten* (enabled) | System Green (`systemGreenColor`) | Active streaming clients or "Gerade wird nichts wiedergegeben." |
| **Scanning** | `Bibliothek wird eingelesen …` / `Reading your library…` | *Server anhalten* (enabled) | System Orange (`systemOrangeColor`) | Specific scan progress: Folder + count or indeterminate notice |
| **Stopped** | `Server läuft nicht` / `Server is stopped` | *Server starten* (enabled) | Secondary Label (`secondaryLabelColor`) | "Aktivität wird angezeigt, sobald die App wieder mit dem Server verbunden ist." |
| **Empty Library** | `Server läuft` (0 Medien) | *Server anhalten* (enabled) | System Green (`systemGreenColor`) | Prompts "Noch keine Medienordner freigegeben." with *Ordner hinzufügen* active |
| **Error / Refused** | `Die App kann nicht auf den Server zugreifen` | *Server starten* (enabled) | System Red (`systemRedColor`) | Recovery guidance indicating service or token issue |
| **Checking** | `Serverstatus wird geprüft …` | *Server starten* (disabled) | Secondary Label (`secondaryLabelColor`) | "Aktivität wird geladen …" |

---

## 2. Visual Hierarchy & Accessibility Details

### Semantic Color vs. Text Equivalence (`MB-006`, `UX-007`)
- **No Color-Only Information:** In all states (Ready, Scanning, Stopped, Refused, Checking), the server status is represented in full localized prose. Screen readers and users with monochromatic vision receive complete state information without relying on color cues.
- **Contrast Support:** In Dark Mode and Light Mode, the cards utilize system dynamic background colors (`NSBox` card box styling) ensuring high contrast compliant with WCAG 2.1 AA / AAA standards.

### Deterministic Keyboard Focus Order (`UX-017`, `MB-003`)
Tab order follows the natural top-down, card-by-card visual reading flow:
1. `toggle` (*Server starten* / *Server anhalten*) in the Server Status card
2. `add_folders` (*Ordner hinzufügen …*)
3. `rescan_button` (*Neu einlesen*)
4. `folder_picker` (NSPopUpButton selection)
5. `reveal_folder` (*Im Finder zeigen*)
6. `remove_folder` (*Ordner entfernen*)
7. `device_name_field` (Editable NSTextField)
8. `http_port_field` (Editable NSTextField)
9. `save_settings` (*Einstellungen speichern*)

### VoiceOver Accessible Labeling (`UX-009`, `UX-018`)
Dynamic fields have permanent `accessibilityLabel` bindings:
- `overview.accessibility.status` -> Attached to `views.status`
- `overview.accessibility.library` -> Attached to `views.library`
- `overview.accessibility.folders` -> Attached to `views.folders`
- `overview.accessibility.connection` -> Attached to `views.connection`
- `overview.accessibility.activity` -> Attached to `views.activity`
- `overview.accessibility.notice` -> Attached to `views.notice`

### Text Scaling (100% / 150% / 200%) & Reflow (`UX-008`)
- The layout engine (`crates/phairdlna-mac/src/platform/main_window/layout/reflow.rs`) calculates required heights dynamically based on wrapped line estimates.
- At 200% text enlargement, strings wrap cleanly without horizontal truncation or text clipping; the root `NSScrollView` provides smooth vertical scrolling when viewport height exceeds window bounds.

---

## 3. Disconnected Storage Recovery Verification (`Issue #5`)
When an external storage volume is disconnected, `folder_text` automatically updates from simple root listing to an informative diagnostic with recovery action:
- **Observed String:** `[Volume] ist nicht verfügbar — Medien in diesem Ordner sind derzeit nicht verfügbar. Schließe das Laufwerk wieder an und wähle „Neu einlesen“`
- Tested and asserted across all shipped locales (`de-DE`, `en-US`, `en-GB`, `es-ES`, `fr-FR`).
