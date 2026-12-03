<h1 align="center">Coda Nova Mac - Markdown Note Workspace on Windows 10/11</h1>

<p align="center"><i>Coda Nova Mac is a note-taking workspace built around markdown, nested pages, and code blocks. It suits researchers, technical writers, and students who keep long-lived notebooks and need their notes to export cleanly into documents.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Coda Nova Mac on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://turan3322.github.io/coda-nova-mac/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Coda Nova Mac

Coda Nova Mac is a desktop note-taking application from the Coda Nova project, available for Windows 10 and 11. It stores notes as markdown inside a nested page tree, so a notebook can grow from a single quick capture into a structured research archive without changing tools. Unlike simpler markdown editors, it treats pages as a hierarchy rather than a flat list of files, and unlike heavyweight knowledge bases, it keeps your notes in plain text you can read and move anywhere.

The program was built for people who write in layers: a rough draft, a cleaned-up section, then an exported document. On Windows it works with `.md` files, syntax-highlighted code snippets, and export presets aimed at research papers and technical documentation. It sits comfortably beside a reference manager or a source-control client, since the underlying note files stay readable and versionable outside the app.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | Any DirectX 10 capable GPU | DirectX 11 capable GPU |
| Storage | 300 MB free space | 1 GB free space on an SSD |
| Note library | Local folder with read/write access | Folder synced by OneDrive or a Git client |

## What It Does

* Edits markdown with live formatting, table support, and inline preview as you type.
* Organizes notes into nested pages that can be dragged, renamed, and reordered in a sidebar tree.
* Renders fenced code blocks with syntax highlighting across common programming and markup languages.
* Exports notebooks using presets tuned for research writing, including heading and citation styles.
* Searches across every page in the workspace and jumps directly to the matching line.
* Keeps note files on disk as plain `.md` documents that other editors can open without conversion.
* Captures quick notes into a scratch page before you decide where they belong in the tree.

## Why It's Useful

A long research project usually starts as scattered text files, half in a word processor and half in a notes app, and the moment you need to reorganize it everything breaks. Keeping notes as nested markdown pages means the structure is visible while you write, and moving a section is a drag rather than a copy-paste job across three documents.

Code-heavy documentation is another case where plain editors fall short. If your notes include configuration snippets, scripts, or command examples, syntax highlighting and preserved indentation make the difference between a note you can trust later and one you have to re-check against the source.

The export presets matter most at the end of a project. Instead of reformatting headings and footnotes by hand before submitting a draft, you pick a preset and get a document that already follows the layout you need, while the original markdown stays untouched for the next revision.

## Getting Started

1. Download the Windows installer from the releases page and run it, accepting the default install location.
2. Launch Coda Nova Mac and choose a folder for your note library when the first-run dialog appears.
3. Open Settings > Editor and turn on autosave so edits are written to disk as you type.
4. Create your first page from the sidebar, give it a title, and paste in a paragraph of markdown.
5. Press Ctrl+E to open the export dialog and confirm a preview renders before you save.

## Common Tasks

**Build a nested notebook for a paper.** Right-click the library root, choose New Page, and name it after the paper. Add child pages from the same menu for each section, then drag them into the order you plan to write.

**Insert a code sample that stays readable.** Type three backticks, name the language, and paste the snippet. The editor highlights it immediately and keeps indentation intact on export.

**Export a draft with research formatting.** Open the page, press Ctrl+E, and pick the research writing preset from the dropdown. Choose a destination and click Export to write the document.

**Find where you mentioned a term.** Press Ctrl+Shift+F, type the term, and the results panel lists every page with a preview line. Click a result to open that page at the matching position.

## FAQ

### Does Coda Nova Mac store notes in a proprietary format?
No. Pages are saved as ordinary markdown files in the library folder you choose, so you can open them in any text editor or commit them to a repository.

### Can I use an existing folder of markdown files as my library?
Yes. Point the first-run dialog or Settings > Library at that folder, and Coda Nova Mac indexes the files and builds the page tree from the directory structure.

### How do export presets differ from each other?
Each preset sets heading styles, numbering, and citation handling for a particular output type. You can preview the result before saving and switch presets without altering the source notes.

### Does the app work offline?
Yes. Editing, search, and export all run locally, and no network connection is needed unless your library folder happens to be on a synced drive.

## Notes

Coda Nova Mac is a product of the Coda Nova project. Windows is a trademark of Microsoft Corporation. Other product and company names mentioned here belong to their respective owners.