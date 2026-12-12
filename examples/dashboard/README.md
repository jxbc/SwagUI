# SwagUI Dashboard

A Rust/Slint dashboard with light and dark themes, Jelly buttons, rounded Jelly inputs, a smooth gradient area chart and searchable tables. The platform selector includes Facebook, TikTok, Telegram and Cloud Engine.

```powershell
cargo run -p swag-ui-dashboard
```

The example uses demo data, including the reference's $26,892.33 earnings. Period changes use illustrative totals. Links and events created in the app are kept in memory until the app closes. Platform selection filters the workspace; it does not connect external accounts. Messages and customers start empty.

Cloud Engine has its own overview, infrastructure, funnels, payment systems, Proxy/VPN, Antidetect Engine and Android emulator sections. The initial overview shows a $86.40 balance, $13.00 spent in 30 days, three servers and two sites. Create a site with a domain, a server and optional HTML, then select it and open its local preview. Funnels associate a site with an ordered list of steps entered one per line. Other sections save local configuration records; they do not connect services or start virtual machines.

Cloud data persists in `%LOCALAPPDATA%/<workspace name>/cloud-engine/cloud.json`. Site previews are written under the adjacent `sites` directory. On other platforms, the system temporary directory is used. This is a local prototype: it does not provision remote servers, register domains, process payments or publish sites to the Internet.

The shared layout, platform list and navigation are in `ui/app-window.slint`. Data, filtering and link creation are in `src/main.rs`. Replace `Dashboard::demo()` with your data source when connecting a backend. Theme colors come from `SwagTheme`.

The window starts at 1240 × 820 and supports sizes down to 880 × 680. Use the moon/sun button or Settings to switch themes.

## Create a project

From the SwagUI directory:

```powershell
.\scripts\New-SwagApp.ps1 TRYTON
```

This creates a sibling `TRYTON` directory with its own Cargo project, the dashboard, the local SwagUI dependency and the Jelly renderer patch. Existing destinations are never overwritten.

Choose another destination or create and run immediately:

```powershell
.\scripts\New-SwagApp.ps1 MyApp -Destination D:\apps\MyApp -Run
```

PowerShell 7 and the same Rust/MSVC tools as SwagUI are required. Keep the local SwagUI directory available at the generated dependency path.
