<h1 align="center">O And O Shutup 10 - Privacy Hardening Utility for Windows 10/11</h1>

<p align="center"><i>O And O Shutup 10 is a privacy hardening tool that turns off Windows telemetry, background services, and ad suggestions through a simple checklist. It is aimed at home users and small office administrators who want control over what Windows reports and runs behind the scenes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-166534?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="O And O Shutup 10 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://dansari804.github.io/o-and-o-shutup-10/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About O And O Shutup 10

O And O Shutup 10 is a privacy hardening utility for Windows 10 and 11 that applies tweaks to telemetry, background services, advertising, and suggestion features. It is an independent project rather than a Microsoft product, and unlike registry scripts or manual Group Policy editing, it collects every change in one window with a description next to each item and a record of what has been modified.

The program was built for home and small office machines where nobody has time to audit a fresh Windows install item by item. It works directly against Windows settings and scheduled tasks, so it touches the same areas that privacy guides describe by hand. It sits alongside your antivirus, backup tool, and other utilities without conflict, and it can log every change to a text file so a technician can review what happened later.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 version 1809 or later | Windows 11, current release |
| CPU | 1 GHz dual-core | Any modern x64 processor |
| RAM | 2 GB | 4 GB or more |
| Network | Needed for downloading updates | Stable connection for update checks |
| Storage | 200 MB free | 500 MB free for logs and backups |
| Permissions | Administrator account | Administrator account with a restore point |

## What It Does

* Disables telemetry and diagnostic data collection services that Windows runs in the background.
* Turns off advertising ID tracking and suggested content in the Start menu and lock screen.
* Blocks scheduled tasks tied to feedback, compatibility, and usage reporting.
* Removes or disables consumer features such as app suggestions and Windows tips.
* Restricts background services that phone home or run without user input.
* Creates a system restore point and logs all changes before applying them.
* Reverts selected tweaks or restores the default state with a single action.

## Why It's Useful

Windows ships with a long list of services and scheduled tasks that exist mainly to send diagnostic data, show suggestions, or run background maintenance that many people never asked for. Doing it by hand means hunting through Settings, the Services console, Task Scheduler, and the registry, then remembering what you changed months later when something breaks. O And O Shutup 10 puts all of that in one place and records what was touched.

On a small office machine shared by a handful of people, that record matters. If a printer stops working after a tweak, you can look at the log, spot the service you disabled, and switch it back without reinstalling or hunting through documentation. The same applies when a new Windows update quietly re-enables something you turned off.

The undo path is the other reason people keep it around. Most privacy scripts offer no clean way back. This tool keeps track of the items it changed and lets you reverse them, which makes it safe to try settings you would otherwise avoid touching.

## Getting Started

1. Download the installer from the releases page, run it, and accept the administrator prompt so the tool can modify system settings.
2. Before changing anything, open the Actions menu and select Create System Restore Point.
3. Open the Actions panel and enable the log file option so every change is written to a text file you can find later.
4. Work through the tabs one at a time: start with the Telemetry and Services tabs, tick the items you understand, and read each description before applying it.
5. Click Apply Changes and wait for the progress bar to finish.
6. Open the Log tab or check the log file to confirm the changes were recorded, then restart Windows so the services and tasks pick up the new state.

## Common Tasks

**Turn off telemetry and diagnostic reporting.** Open the Telemetry tab, tick Disable Telemetry and Disable Diagnostic Tracking, then press Apply Changes. The status column updates to show each item as applied.

**Remove suggested content from the Start menu.** Go to the Ads and Suggestions tab, enable the options for suggested apps and Windows tips, and apply. A restart clears the existing suggestions.

**Review and undo a tweak.** Open the Log tab to see every change made, find the item you want to reverse, and untick it in its original tab. Press Apply Changes and the tool restores the previous state.

**Export a change log for a technician.** Open the Actions menu and select Save Log to File. Pick a location on a shared drive and hand the file to whoever maintains the machine.

## FAQ

### Does O And O Shutup 10 need to run at every startup?

No. It applies changes once and then steps out of the way. You only need to open it again when you want to adjust a setting, check the log, or reverse something.

### Can a Windows feature update turn my tweaks back on?

Yes, in some cases. Larger updates occasionally re-enable services or scheduled tasks. Reopen the tool after a major update and review the tabs; items that were reverted will show as not applied, and you can reapply them.

### Will disabling services break Windows Update or the Microsoft Store?

Not if you leave those items alone. The tool separates update-related and Store-related services from telemetry ones, so you can disable reporting without cutting off patches or app installs.

### What happens if I apply a change and something stops working?

Open the Log tab, find the item, and untick it, then press Apply Changes. If the machine will not start normally, boot into Safe Mode and use the restore point the tool created before your first change.

## Notes

O And O Shutup 10 is an independent project and is not affiliated with Microsoft. Windows and Windows 10/11 are trademarks of Microsoft Corporation. Available settings and their effects may differ between Windows builds.