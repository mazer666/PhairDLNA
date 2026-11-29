# Device Trial Log: trial-001 (VLC on macOS)

- **Trial ID:** trial-001
- **Evidence Type:** `automated_fixture`
- **Device:** Apple Mac (Darwin 24 / macOS 15.x)
- **Firmware:** macOS 15.1
- **Client Application:** VLC media player 3.0.24
- **Media Format:** MP4 / AAC / HTTP range
- **Server Commit:** `9300c03`
- **Fixture / Script:** `scripts/run-device-interop-test.sh`
- **Tested At:** 2026-11-17
- **Tester:** Volker / Antigravity

## Protocol & Execution Trace
1. **SSDP Discovery:** Live daemon advertises root device and services (`urn:schemas-upnp-org:service:ContentDirectory:1`).
2. **Device Description:** Fetched `/description.xml` returning valid UPnP XML and service list.
3. **SOAP Browse:** BrowseDirectChildren on container `"0"` returns media items with DIDL-Lite metadata.
4. **Playback & Range Seeking:**
   - Full GET request served with HTTP 200 and Content-Length.
   - Byte-Range GET `Range: bytes=10-20` returned HTTP 206 Partial Content (`Content-Range: bytes 10-20/...`).
5. **Observed Outcome:** `WORKS`.
