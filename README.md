<h1 align="center">Stellar Splitter For Outlook 5 - PST Splitting Tool on Windows 10/11</h1>

<p align="center"><i>Stellar Splitter For Outlook 5 is a Windows utility that divides oversized Outlook PST files into smaller, manageable pieces. It is made for people whose mailbox archives have grown past what Outlook handles comfortably, whether from years of email or company-wide retention policies.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=24292e" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-3fb950?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Stellar Splitter For Outlook 5 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://zhiwest2005.github.io/stellar-splitter-for-outlook-5/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Stellar Splitter For Outlook 5

Stellar Splitter For Outlook 5 is a PST splitting utility from Stellar Information Technology, a vendor known for its data recovery and email management tools. What sets it apart from simply archiving mail inside Outlook is that it splits an existing PST file by size, date range, or email ID into several smaller PSTs without touching the originals.

It was built for the everyday problem of PST files that no longer fit their purpose: archives too large to back up, mailboxes that hit Outlook's size limits, or a single PST holding a decade of correspondence that is hard to search and slower to open. On Windows it sits alongside Outlook itself, reading the PST directly so you can carve out workable pieces and keep using Outlook as usual.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1 GHz dual-core | 2 GHz quad-core or faster |
| RAM | 2 GB | 8 GB |
| GPU or network | Not required | Network share access for output PSTs |
| Storage | 200 MB free for installation | Free space roughly twice the source PST size |
| Source files | Outlook PST created with Outlook 2003 or later | Unencrypted or password-known PST for smoother splitting |

## What It Does

* Splits a single PST into multiple smaller PST files by a size threshold you choose.
* Divides mailboxes by date range, isolating messages sent or received within a selected period.
* Splits by email ID so you can target specific messages or ranges.
* Applies password protection to the PST archives it produces.
* Processes several PST files in one batch instead of one at a time.
* Saves split output to a folder or drive of your choosing.
* Leaves the original PST untouched so nothing is lost during the operation.

## Why It's Useful

If your PST has crept past Outlook's practical size limit, opening it becomes a waiting game and backups take forever. Splitting it into smaller files keeps Outlook responsive and makes each piece small enough to copy to a USB drive or cloud folder without timing out.

For long-term archiving, one enormous PST is a liability: if it corrupts, everything is at risk. Splitting by year or by size produces separate files that are easier to store, move, and recover individually, and password protection means sensitive mail can travel safely.

Bulk splitting matters when you are cleaning up after a migration or consolidating several user mailboxes. Running a whole folder of PSTs through the batch option in one pass saves the repetitive work of opening each file and repeating the same settings.

## Getting Started

1. Download the Stellar Splitter For Outlook 5 installer and run it, then click Install on the welcome screen and wait for the finish prompt.
2. Launch the program and choose Split PST File from the main window.
3. Use Browse to select the PST you want to split and let the tool scan it.
4. Pick your splitting method, set the value for size, date, or email ID, and choose an output folder with enough free space.
5. Tick the password-protect option if you want the new archives locked, then press Split.
6. When the completion screen appears, open the output folder and confirm each new PST opens in Outlook.

## Common Tasks

**Split a PST by size.** Choose Split PST File, select the source, and choose the By Size option with your target, for example 2 GB. Set the output folder and press Split; you get a numbered series of PSTs, each at or under that size.

**Split by year.** Select By Date, enter the start and end dates for the period you want to separate, and run the split. This is handy for pulling one year of email into its own archive.

**Protect the output.** Tick the password option on the settings screen, enter and confirm a password before starting. The finished PSTs open only after the password is entered in Outlook.

**Process a whole folder.** Use the Bulk Split option, add the PST files, apply one rule to all of them, and run the queue. Each source produces its own set of split files in the chosen folder.

## FAQ

### Can it split a PST that is already password-protected?
Yes, as long as you know the password. The tool asks for it when it opens the file; without the correct password the PST cannot be read.

### Does splitting change the original PST file?
No. The original stays exactly as it was, and the split copies are written to the output folder you select. You can delete or archive the source afterwards if you wish.

### Will the split PSTs open in any version of Outlook?
The output is standard PST format and opens in Outlook 2003 and later. Very old Outlook versions may not read files produced with the newer Unicode format.

### How long does splitting take?
It depends on PST size and your disk speed. A multi-gigabyte file can take several minutes; the progress bar shows the current stage and the completion screen tells you when all files are ready.

## Notes

Stellar Splitter For Outlook 5 is a commercial product of Stellar Information Technology Pvt. Ltd. Outlook and Windows are trademarks of Microsoft Corporation. Feature availability and interface details may differ between releases; refer to the vendor's documentation for the exact version you install.