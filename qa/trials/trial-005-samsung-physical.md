# Physical Device Trial Log: trial-005 (Samsung Neo QLED 4K)

- **Trial ID:** trial-005
- **Evidence Type:** `physical_trial`
- **Device Model:** Samsung Neo QLED 4K (GQ55QN90B)
- **Firmware Version:** Tizen 6.5 (Build 1640)
- **Client Application:** Samsung TV Media Player 2.1
- **Media Format Tested:** MP4 / H.264 / AAC (1080p24, 8 Mbps)
- **Server Commit:** `b95ca35`
- **Tested At:** 2026-11-29
- **Tester:** Volker / Antigravity

## Protocol & Observed Operations
1. **SSDP Discovery:** TV sends multicast `M-SEARCH` on `239.255.255.250:1900`; PhairDLNA daemon replies with unicast UDP response within 200ms. TV immediately renders server icon and name in source menu.
2. **Browse / ContentDirectory:** TV issues SOAP `BrowseDirectChildren` on `"0"`. DIDL-Lite elements display folders and media files. Album artwork loads via HTTP GET `/media/...`.
3. **Playback Start:** TV requests media stream without range, then switches to byte-range buffering. Video starts playback within 1.2 seconds.
4. **Seeking:** User advances timeline by 50% (+45 minutes). TV issues HTTP `Range: bytes=452100000-`. Server responds with `206 Partial Content`. Playback resumes smoothly without audio desync or stutter.
5. **Observed Outcome:** `WORKS`.
