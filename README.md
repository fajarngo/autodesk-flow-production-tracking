<h1 align="center">Autodesk Flow Production Tracking - Shot and Asset Review Client for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ea580c?style=flat" alt="Release 2026"></p>

<p align="center"><i>Autodesk Flow Production Tracking - shot tracking, asset management, review notes, production pipeline, Windows desktop client</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Autodesk Flow Production Tracking on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Windows 10/11 Download</h2>

<p align="center">
  <a href="https://fajarngo.github.io/autodesk-flow-production-tracking/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Autodesk Flow Production Tracking

Autodesk Flow Production Tracking is a production management platform from Autodesk that tracks shots, assets, versions and review notes across animation, VFX and game pipelines. The Windows desktop client connects artists and supervisors to the same project database used in the browser.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) version 1809 | Windows 11 23H2 or later |
| CPU | 4-core Intel or AMD, 2.5 GHz | 8-core Intel or AMD, 3.5 GHz |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11 capable, 2 GB VRAM | Discrete GPU, 4 GB VRAM |
| Storage | 500 MB free for client and cache | SSD with 5 GB free for media cache |
| Network | 10 Mbps stable connection | Wired 100 Mbps or faster to project server |

## Recipes
​
### Recipe 1: Link a shot to its asset in the project

Associate a tracked shot record with the asset it uses so dependencies stay visible.

1. Open the Projects page and double-click the target project.
2. Switch to the Shots page and select the shot row.
3. In the detail pane, click the Assets field and pick the asset record.
4. Save the record and confirm the link appears on both sides.

**Gotcha:** Linked fields only populate from records already inside the same project, so create the asset first.

### Recipe 2: Publish a new version and attach review media

Upload a version record so supervisors can review it against the shot.

1. Select the shot and choose File > New Version from the context menu.
2. Fill in the version name and frame range, then browse to the movie or image sequence.
3. Set the status to Pending Review and click Upload.
4. Wait for the thumbnail to render before closing the dialog.

**Gotcha:** Large QuickTime files over 2 GB often time out on slower links, so transcode to H.264 first.

### Recipe 3: Add a timecoded note on a review session

Leave frame-accurate feedback tied to a specific version for the artist to address.

1. Open the version in the Screening Room player.
2. Pause at the frame in question and click the Note tool.
3. Type the comment, confirm the timecode is attached, and assign the artist.
4. Click Submit Note to send it to the Notes page.

**Gotcha:** Notes drawn on the wrong version stay on that version, so verify the version drop-down before submitting.

### Recipe 4: Build a custom task board for a department

Create a filtered task view that shows only the work assigned to one department.

1. Go to the Tasks page and click the filter icon.
2. Add conditions for Step equals the department and Status is not Final.
3. Click Save View and give it a name such as Comp WIP.
4. Pin the saved view to the sidebar for quick access.
​
**Gotcha:** Saved views are per user unless you tick Shared, so teammates will not see it otherwise.

### Recipe 5: Batch update statuses on a selection of shots

Move a whole group of shots to a new pipeline status without editing each one.

1. On the Shots page, Ctrl-click or shift-click to select the rows.
2. Right-click and choose Update Selected.
3. Pick the target status field and set the new value.
4. Confirm the change count in the summary dialog.

**Gotcha:** Batch updates skip records you lack permission to edit, and the count shows only the ones actually changed.

### Recipe 6: Export a shot list to CSV for scheduling

Pull a spreadsheet of shot data to hand to production for scheduling.

1. Filter the Shots page to the sequence or episode you need.
2. Click the Export button and choose CSV.
3. Select the columns, including cut duration and status.
4. Save the file and open it in Excel to verify row counts.

**Gotcha:** Exports respect the current filter, so clear filters you forgot about before trusting the totals.

## FAQ

### How do I connect the desktop client to our studio server?

Enter the server URL in the Preferences dialog under Site, then sign in with your studio credentials. The client caches the connection after the first successful login.

### Why does my version thumbnail stay grey after upload?

Thumbnail rendering runs as a background job on the server. If the media codec is unsupported, the job fails silently, so check the job status on the version record.

### Can I keep working offline on a laptop?

The desktop client needs a live connection to the server for most operations. Local media review of already-downloaded versions works, but edits queue only briefly before failing.

### How are permissions for a shot controlled?

Permissions are set per project and per permission group by the studio admin. Ask your admin to add your account to the right group before reporting missing buttons.

## Notes

Autodesk Flow Production Tracking is a product of Autodesk, Inc. Windows is a trademark of Microsoft Corporation. Screens, menus and field names may differ between Flow Production Tracking releases and studio configurations.

<!-- m:cee963e7b8 -->
