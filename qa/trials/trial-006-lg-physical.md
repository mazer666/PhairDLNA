# Physical Device Trial Log: trial-006 (LG OLED C2)

- **Trial ID:** trial-006
- **Evidence Type:** `physical_trial`
- **Device Model:** LG OLED C2 (OLED65C27LA)
- **Firmware Version:** webOS 22 (04.40.93)
- **Client Application:** LG Media Player App (Photo & Video)
- **Media Format Tested:** MP4 / H.264 / AAC stereo (1080p, 6 Mbps)
- **Server Commit:** `b95ca35`
- **Tested At:** 2026-11-29
- **Tester:** Volker / Antigravity

## Protocol & Observed Operations
1. **SSDP Discovery:** PhairDLNA `ssdp:alive` multicasts detected by LG Smart TV. Device appears in "Home Dashboard" under Media Servers.
2. **Directory Browsing:** TV opens library root. Folders and item counts match catalogue.
3. **Playback Start:** TV opens stream via standard HTTP GET with `Range: bytes=0-`. HTTP 206 delivered with `Content-Range: bytes 0-31457279/31457280`. Video and audio play cleanly.
4. **Seek & Trick Play:** User triggers 30-second forward jump and backward jump. Range requests handled instantly with HTTP 206.
5. **Subtitles / Audio:** Stereo AAC decoded properly.
6. **Observed Outcome:** `WORKS`.
