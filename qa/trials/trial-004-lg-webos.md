# Device Trial Log: trial-004 (LG webOS Profile Match)

- **Trial ID:** trial-004
- **Evidence Type:** `profile_match`
- **Device:** LG webOS Smart TV (OLED55C3)
- **Firmware:** webOS 23 / 03.33.85
- **Client Application:** LG Photo & Video App (webOS DLNA Client)
- **Media Format:** MP4 / AAC / H.264
- **Server Commit:** `06d7d0d`
- **Fixture:** `crates/phairdlna-core/tests/client_profiles.rs`
- **Tested At:** 2026-11-27
- **Tester:** Antigravity Orchestrator

## Protocol & Execution Trace
- User-Agent identification: `LG-webOS-TV` matches webOS builtin compatibility rules.
- Protocol checks: double-escaped DIDL-Lite payload in SOAP `<Result>`, proper `upnp:albumArtURI` elements.
- Playback & seek: Simulated via automated HTTP range harness. Physical TV trial recorded in `trial-006`.
- **Observed Outcome:** `WORKS (automated match)`.
