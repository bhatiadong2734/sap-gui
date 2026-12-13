<h1 align="center">Sap GUI - Enterprise Client Access on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0891b2?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Sap GUI - SAP client, transaction navigation, session management, Windows desktop connectivity</i></p>

<p align="center"><img src="./assets/cover.png" alt="Sap GUI on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Deploy on Windows 10/11</h2>

<p align="center">
  <a href="https://bhatiadong2734.github.io/sap-gui/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Sap GUI

Sap GUI is the official desktop client from SAP SE for connecting to SAP application servers. It renders SAP screens natively on Windows, providing transaction navigation, multi-system logon, and session handling for ERP, CRM, and related modules.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | 1 Mbps stable connection | LAN or VPN with low latency |
| Storage | 500 MB free disk space | 1 GB free for logs and patches |
| SAP backend | SAP Basis 7.00 or later | SAP S/4HANA with latest kernel |

## Recipes

### Recipe 1: Add a second SAP system to the logon list

Set up a new system entry so you can log on without editing configuration files by hand.

1. Open SAP Logon from the Start menu.
2. Click the Systems tab, then right-click any folder and choose Add System.
3. Enter a description, the application server hostname, and the system number (for example 00).
4. Click Finish and confirm the connection name appears in the tree.

**Gotcha:** The system number is two digits only; a three-digit entry silently fails to resolve.

### Recipe 2: Open and manage multiple sessions in one system

Run parallel transactions in the same SAP system to compare data or copy between screens.

1. Log on to your system so a main window is active.
2. Use the menu path System > Create Session, or press the new-session icon.
3. Repeat until you have the number of sessions you need (default limit is 6).
4. Close sessions with /n or the window close button rather than leaving them idle.

**Gotcha:** The session limit is set by the RSPARAM rdisp/max_alt_modes on the server, so you cannot exceed it client-side.

### Recipe 3: Jump straight to a transaction code

Skip the menu tree and land directly in a known transaction screen.

1. Type the transaction code, such as SE80 or VA01, in the command field at the top left.
2. Press Enter or the checkmark icon to execute it.
3. Use /nSE80 from inside a transaction to replace the current screen with a new one.

**Gotcha:** Prefix without a slash (/n) keeps the old transaction in the stack, so repeated calls pile up memory in long sessions.

### Recipe 4: Export a report to a local file

Download an ALV or list output to Excel or a text file for offline review.

1. Run the report and let the result list or grid display.
2. In ALV output, click the spreadsheet icon or use List > Export > Local File.
3. Choose the file type (XLSX, CSV, or unconverted text) and pick a save location.
4. Confirm the file path and open it in the target application.

**Gotcha:** Very large exports hit the memory limit and truncate silently; split the run with report selection criteria first.

### Recipe 5: Save and reuse your logon favorites

Pin frequently used transactions to the SAP Easy Access favorites folder so they survive logoff.

1. Right-click the Favorites folder in the tree and choose Insert Transaction.
2. Type the transaction code and a display name, then confirm.
3. Reorder entries by dragging them within the folder.
4. Log off and back on to verify the favorites persisted for your user ID.

**Gotcha:** Favorites are stored per user in table SMEN_BUFFI, so a new user ID starts with an empty list.

### Recipe 6: Switch the GUI theme and font size
​
Adjust readability on high-DPI monitors without changing the system profile.

1. Open the SAP Logon options with the gear icon or the menu path Options.
2. Go to the Theme tab and pick a theme such as Belize or Signature.
3. Set the font size and color scheme on the same panel.
4. Click OK, then restart SAP Logon for the theme to apply to new sessions.

**Gotcha:** Theme changes apply only after a full client restart, not just a logoff from the current session.

## FAQ

### How do I clear a locked SAP session on my own user?

Open SM04 in a working session, select your user entry, and use the delete or end-session option. Server-side locks remain until the transaction finishes or an administrator uses SM12.

### Why does SAP Logon show a connection but the logon fails?

Usually a hostname or port mismatch: verify the system number, the message server port (36xx), and that the SAP router string is correct. Test with the ping service in SAP Logon.

### Can I run multiple SAP systems at the same time?

Yes. SAP Logon supports parallel sessions across different systems from one client; each system connection keeps its own session pool.

### Where are the client logs for a failed connection?
​
The trace files live under the SAP GUI installation folder in the sapgui\trace directory, with network traces enabled in the Options dialog first.

## Notes
​
Sap GUI is a product of SAP SE. This page is an independent reference and is not affiliated with or endorsed by SAP. SAP and Sap GUI are trademarks of SAP SE in Germany and other countries.

<!-- m:a5622d8faa -->

