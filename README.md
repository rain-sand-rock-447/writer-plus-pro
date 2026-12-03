<h1 align="center">Writer Plus Pro - Long-Form Writing Workspace on Windows 10/11</h1>

<p align="center"><i>Writer Plus Pro is a distraction-free writing environment built for novels, theses, and extended research drafts. It gives Windows users a calm workspace where the manuscript, its outline, and daily writing goals sit in one window instead of being scattered across tabs and folders.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7c3aed?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Writer Plus Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rain-sand-rock-447.github.io/writer-plus-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Writer Plus Pro

Writer Plus Pro is a long-form writing application for Windows, published by Writer Plus Software, that puts the manuscript at the center of the screen and pushes every other control to the margins. Unlike general-purpose word processors, which treat a 90,000-word novel the same way they treat a two-page memo, it is organized around chapters, scenes, and outlines. Unlike plain text editors, it remembers structure and tracks progress over months of work.

It was designed for people who write in long arcs: novelists working through drafts, graduate students assembling a thesis, and researchers drafting reports from notes. On a Windows machine it sits alongside your existing tools rather than replacing them, storing documents in open formats you can open elsewhere and coexisting with your reference manager, cloud sync folder, or backup service.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit, version 1809) | Windows 11 (64-bit) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 11 capable | DirectX 12 capable |
| Storage | 300 MB free space | 1 GB free space on an SSD |
| Display | 1280 x 720 | 1920 x 1080 or higher |

## What It Does

* Hides the interface down to a single text column so only the sentence you are typing is visible.
* Scrolls the page so the active line stays fixed at the vertical center of the screen during drafting.
* Dims every paragraph except the one being edited to reduce visual noise while revising.
* Builds a navigable outline from chapter and scene headings, letting you jump anywhere in the manuscript.
* Tracks daily word counts against a session goal and shows a running total for the current draft.
* Saves snapshots of the document at intervals so earlier versions can be restored after a bad editing pass.
* Exports the finished manuscript to DOCX, PDF, EPUB, and plain text formats.

## Why It's Useful

Long documents have a way of turning into a mess of files. One folder holds chapter one, another holds revisions, and the actual current draft is somewhere in between. Writer Plus Pro keeps the whole manuscript in one document with an outline that mirrors its real structure, so moving a scene from chapter four to chapter two is a drag in the outline panel instead of a copy-and-paste operation across five files.

The typewriter and focus modes address a subtler problem: it is genuinely hard to keep writing when the screen is full of toolbars, comments, and the last three paragraphs you already want to rewrite. Putting the active line at the center and fading everything else makes the next sentence the only thing in view, which is often enough to keep going.

Session goals matter more than they sound. A novel is written in hundreds of small sittings, and seeing that you hit 800 words today, or that you are 12,000 words from your target draft length, turns an overwhelming project into something with visible edges.

## Getting Started

1. Download the installer from the releases page and run it, accepting the default install location.
2. Launch Writer Plus Pro from the Start menu and create a new document from the welcome screen.
3. Open Settings > Editor and turn on Typewriter Mode to center the active line.
4. Open Settings > Goals and set a daily word target that matches your realistic output, such as 500 or 1,000 words.
5. Type your first paragraph, then press Ctrl+S and confirm the document appears in your chosen save folder.

## Common Tasks

**Start a novel with chapters and scenes.** Create a new document, then use the outline panel on the left to add a chapter heading and scene headings beneath it. Typing under a heading automatically files the text into that section.

**Run a timed writing sprint.** Open the Session panel, set a 25-minute timer and a word goal, and begin typing. The panel shows elapsed time and words written without interrupting the editor view.

**Reorganize the manuscript.** Drag a scene heading in the outline panel to a new position in another chapter. The corresponding text moves with it, including all paragraphs beneath that heading.

**Export a submission copy.** Choose File > Export, select DOCX or PDF, and pick a destination folder. The export applies the manuscript's chapter structure as document headings and section breaks.

## FAQ

### Does Writer Plus Pro work with cloud sync folders?

Yes. Documents can be saved inside a OneDrive, Dropbox, or Google Drive folder, and the app writes changes to disk as you type so sync clients pick them up normally. Avoid editing the same document from two machines at once.

### Can I import an existing Word manuscript?

Yes. Use File > Import and select a DOCX file, and Writer Plus Pro will convert heading styles into outline entries. Imported documents keep their paragraph formatting and can be reorganized in the outline panel afterward.

### What happens to my snapshots if I uninstall the app?

Snapshots are stored in a folder under your user profile and are not deleted by the uninstaller. Copy that folder somewhere safe before uninstalling if you want to keep the version history.

### Does it support right-to-left or non-Latin scripts?

The editor handles Unicode text, including Arabic, Hebrew, Cyrillic, and CJK characters, with right-to-left paragraph direction available in Settings > Editor. Font selection is per document, so you can set a script-appropriate typeface.

## Notes

Writer Plus Pro is a product of Writer Plus Software. Windows is a trademark of Microsoft Corporation. Other product names mentioned here are the property of their respective owners and are used for identification only.