# ADR 0002 · Adaptive interface and preferences

Accepted for stage 2 on 2026-12-21.

- Keep native HTML controls, Vue components and CSS tokens for the Material 3 inspired interface. Use two small typed registries and browser history for navigation. Reconsider a router when routes need parameters, guards or reader session restoration.
- Select layouts by available space. Viewport segments are an enhancement on supporting dual-screen devices. Resizing across a breakpoint preserves the selected category. Current WebView support for container queries, dialog and modern CSS is assumed. Device verification is still needed.
- Keep interface preferences in the same WebView storage as stage 1. A versioned allowlist provides one migration and validation boundary for future export and sync. No settings are written to SQLite in parallel. Clearing WebView data can remove these choices.
- Use the official @tauri-apps/api 2.13.0 core invoke helper for one read-only command. Return masked path aliases, never user home directories or full environment reports. Use Git at compile time only. Source archives without a repository show the localized unavailable value.
- Use @lucide/vue 1.94.0 for named imports. The registry marks the older lucide-vue-next package deprecated. Checked Vue peer compatibility, dependency counts, license notices and OSV before installation. The two new packages have no runtime dependencies of their own. Retain the Feather MIT notice alongside Lucide ISC. Only named icons, the Tauri helper and the app's offline assets are required at runtime.
- The production JavaScript bundle measures 70.08 kB gzip on the verification host, up from 49.33 kB. The uncompressed design assets dominate disk size. Consider optimized asset formats after measuring device startup. Keep original artwork intact.

The next development brief controls library implementation. Navigation in this stage grants no permission to read books or connect to a server.
