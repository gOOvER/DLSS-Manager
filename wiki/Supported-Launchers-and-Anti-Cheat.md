# 🎮 Supported Launchers, Star Citizen & Anti-Cheat Protection

**DLSS Manager** automatically scans all connected drives (`A:\` through `Z:\`) for installed games across **9 launchers** while protecting against anti-cheat conflicts and leftover uninstalled folders.

---

## 1. All 9 Supported Game Launchers

| Launcher | Detection & Verification Mechanism | Key Features |
| :--- | :--- | :--- |
| **Steam** | Windows Registry (`HKCU`/`HKLM`) + `libraryfolders.vdf` + `appmanifest_*.acf` + `loginusers.vdf` | Filters uninstalled leftover folders in `steamapps\common` against active `.acf` manifests; auto-detects your `Steam64 ID` and resolves 2025/2026 SHA-1 hashed cover & hero artwork |
| **Star Citizen (RSI Launcher)** | `%APPDATA%\rsilauncher\logs\log.log` + multi-drive scan (`StarCitizen\LIVE`, `PTU`, `EPTU`, `TECH-PREVIEW`, `HOTFIX`) | Dedicated card per channel (`LIVE`, `PTU`, etc.), automatic binding to the `"Squadron 42 - Star Citizen"` NVIDIA DRS profile, built-in cover artwork & EAC-safe DRS mode |
| **Battle.net** | `C:\ProgramData\Battle.net\Agent\product.db` (Protobuf parser) + Windows Uninstall Registry | Verifies active flavor subdirectories (`_retail_`, `_classic_`, `_ptr_`, `_beta_`) for real game executables and filters uninstalled ghost folders |
| **Epic Games** | `C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests\*.item` + `LauncherInstalled.dat` | Verifies every `.egstore` directory against active Epic manifests (`bIsIncompleteInstall != true`) so leftover folders from uninstalled games are ignored |
| **GOG Galaxy** | `HKLM\SOFTWARE\WOW6432Node\GOG.com\Games\*` + multi-drive scan (`GOG Games`) | Resolves install paths, titles, and primary executables directly from the GOG registry |
| **EA App / Origin** | `C:\ProgramData\EA Desktop\InstallData` + Registry + multi-drive scan (`EA Games`) | Automatic discovery of EA Desktop libraries across all drives |
| **Ubisoft Connect** | `HKLM\SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs\*` + multi-drive scan (`Ubisoft Game Launcher\games`) | Detects all Ubisoft Connect installations via registry and drive libraries |
| **Xbox / PC Game Pass** | `.GamingRoot` + `MicrosoftGame.config` across all drives (`XboxGames`) | Resolves `Content\` subdirectories, display names, and local splash/logo artwork from `MicrosoftGame.config` |
| **Custom Folders** | User-configured directories in **⚙️ Settings → Custom Game Folders** + drive scan (`Games`, `Spiele`, `PC Games`) | Accepts both single game folders and multi-game parent libraries; automatically drops standalone duplicates if a game is already installed under an official launcher |

---

## 2. 🚀 Special Guide: Star Citizen & EasyAntiCheat (EAC)

**Star Citizen** benefits tremendously from DLSS 4 / 4.5 Transformer upscaling (much sharper cockpit MFD text, cleaner HUD elements, and crisp distant ship hulls), but has two important technical characteristics:

### How Does EasyAntiCheat Handle `Bin64\nvngx_dlss.dll` in Star Citizen?
1. Star Citizen uses **EasyAntiCheat (EAC)** together with the **Vulkan** renderer. After NVIDIA driver or EAC module updates, replacing `LIVE\Bin64\nvngx_dlss.dll` on disk can cause Star Citizen to reject NGX initialization (`GPU: DLSS Support = Unavailable`).
2. **Recommended & Protected Setup (`🛡️ Driver DRS Only`):** DLSS Manager protects Star Citizen as **`driver_override_only`** so **Update All** leaves the original `Bin64\nvngx_dlss.dll` (`v310.2.1.0`) untouched on disk.
3. **How You Still Get DLSS 4.5 Transformer (`Preset K`) Safely:**
   - **Step 1 — Keep the Stock DLL (`Bin64\nvngx_dlss.dll`):** Do not overwrite the bundled DLL on disk. If you updated a GeForce driver and DLSS disappears, also clear `%LOCALAPPDATA%\Star Citizen\starcitizen_*\shaders` and `vulkanshadercache`.
   - **Step 2 — Apply the Driver DRS Preset (`✨ Apply Optimal Preset (Preset K)`):** Clicking **✨ Apply Optimal Preset (Preset K)** writes `NGX_DLSS_SR_OVERRIDE_ID` (`0x10E41E01 = 1`) and **`Preset K`** (`0x10E41DF3 = 0x0B`) directly into the NVIDIA driver profile **`"Squadron 42 - Star Citizen"`** (`starcitizen.exe`). Together with the local NVIDIA **NGX OTA cache (`v310.9.16`)**, the driver injects the latest Transformer Gen 2 model at runtime without modifying any game files.
   - **Step 3 — NVIDIA App Whitelist Unlocker:** Ensures `Disable_*_Override`, `IsOpsSupported`, and `DLSS_Override_No_OPS` are unlocked so NVIDIA App does not reset the Star Citizen DRS profile back to `0`.

### Recommended In-Game Settings for Star Citizen
- **Graphics Renderer:** `Vulkan` *(or DirectX 11)*
- **Upscaling:** `DLSS` (`Quality` or `Balanced` at 1440p / 4K)
- **NVIDIA Driver DRS Preset:** `Preset K` *(Transformer Gen 2)*

---

## 3. 🛡️ Anti-Cheat Tiers & Authenticode Signature Verification

### The 4 Anti-Cheat Categories in DLSS Manager

| Badge | Status Code | Meaning & Behavior in DLSS Manager |
| :--- | :--- | :--- |
| **🟢 Safe (Full DLL Swap & DRS)** | `safe` | No restrictive anti-cheat present (e.g. *Cyberpunk 2077*). Both on-disk DLL updates and NVIDIA Driver DRS presets work without restriction. |
| **🟡 Signed DLLs & Driver DRS Only** | `signed_only` | Game uses anti-cheat (e.g. *Diablo IV*, *Overwatch 2*, *Call of Duty*), but accepts official digitally signed NVIDIA/Intel/Microsoft binaries and Driver DRS presets. Do not inject unsigned third-party wrappers! |
| **🟠 Driver DRS Override Recommended** | `driver_override_only` / `drs_only` | EasyAntiCheat checks the exact file hash of the bundled DLL (e.g. *Star Citizen*). DLSS Manager locks the on-disk DLL update button (`🛡️ Driver DRS Only`) to keep the original DLL intact and configures the game safely via NVIDIA Driver DRS. |
| **🔴 Blocked by Anti-Cheat** | `blocked` | Strict kernel anti-cheat blocks on-disk DLL modifications. Use global or per-game NVIDIA Driver DRS presets only. |

### Automatic PE & Authenticode Verification (`WinVerifyTrust`)
Before copying any downloaded DLL into a game folder, DLSS Manager performs two security checks in [`pe_version.rs`](../src-tauri/src/pe_version.rs):
1. **Win32 PE Header & `VS_FIXEDFILEINFO` Validation:** Confirms the file is a valid 64-bit Windows PE binary (`MZ` / `PE\0\0`) with a readable version resource (preventing corrupted downloads or HTML error pages).
2. **Cryptographic Authenticode Signature Verification (`wintrust.dll!WinVerifyTrust`):** Every NVIDIA DLSS and Streamline binary is verified against the Windows certificate trust chain. Unsigned or tampered binaries are strictly rejected.
