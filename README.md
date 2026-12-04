<!-- Copyright (c) 2026 srt8hellcat2-ui. SPDX-License-Identifier: MIT OR Apache-2.0 -->
<h1 align="center"><img src="assets/nifty/nifty-wordmark.png" alt="NiftyDesign" width="420"></h1>

<p align="center"><b>Design Page Layouts · Open Publisher Files · Export PDF · Save as .designcraft</b></p>

<p align="center">A free, open-source page-layout app for Windows. Design flyers, newsletters and brochures with text frames, shapes, curves and pictures, or open and edit Microsoft Publisher (.pub) files, with no Publisher needed.<br><b>Opens Publisher files from 2002 and newer.</b> Publisher 97, 98 and 2000 files open with partial, experimental recovery.<br>NiftyDesign is an early, unofficial test build.<br><i>Built on DesignCraft by the ArtCraft team.</i></p>

<p align="center">
  <img alt="status: unofficial alpha" src="https://img.shields.io/badge/status-unofficial%20alpha-d9822b">
  <img alt="runs on: Windows x64" src="https://img.shields.io/badge/runs%20on-Windows%20x64-1f6feb">
  <img alt="license: MIT or Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1f6feb">
  <img alt="built on DesignCraft 0.20" src="https://img.shields.io/badge/built%20on-DesignCraft%200.20-2da44e">
  <img alt="build: unsigned" src="https://img.shields.io/badge/build-unsigned-6e7781">
</p>

<p align="center">
  <a href="https://github.com/srt8hellcat2-ui/niftydesign/releases"><img alt="Download for Windows (alpha)" src="https://img.shields.io/badge/DOWNLOAD%20FOR%20WINDOWS-ALPHA-1f6feb?style=for-the-badge&logo=windows&logoColor=white"></a>
</p>

<p align="center"><a href="#will-my-file-open">Will my file open?</a> · <a href="#install">Install</a> · <a href="#bring-your-file-tell-us-what-broke">Bring your file</a> · <a href="docs/KNOWN-LIMITATIONS.md">Known limitations</a> · <a href="https://github.com/srt8hellcat2-ui/niftydesign/issues/new/choose">Report a problem</a></p>

<p align="center"><img src="docs/screenshots/windows-flyer-editor.png" alt="A coffee shop flyer open in the NiftyDesign editor on Windows"></p>
<p align="center"><sub>A flyer built in NiftyDesign, running on Windows.</sub></p>

> [!NOTE]
> NiftyDesign is independent and unofficial. It is not supported by or affiliated with ArtCraft or Microsoft. Microsoft Publisher is a Microsoft trademark. Report problems here, never to the ArtCraft projects.

## What this is, and what to expect

NiftyDesign is the full DesignCraft desktop app with a Publisher importer added. You can open a `.pub` file, edit it, save it as a `.designcraft` document, and export a PDF. Opening a `.pub` never modifies your original file on disk. NiftyDesign opens a converted copy as a new, unsaved document. That copy can look different from what Publisher shows, because some features are lost or simplified (see the table below). Always compare it with your original.

NiftyDesign now shows a notice on every converted .pub: 'This is a converted copy. It can look different from what Publisher shows; some features are lost or simplified, and not every loss gives a warning. Compare it with your original.' The import notes list stays available in the app and in the command-line report.

This is an alpha, and it is honest about that:

- **It has been run by the maintainer on one Windows 11 PC.** Alpha.5 was opened by hand there with a real calendar file (issue 44): the four pages, Table > Calendar > Set Year with undo and redo, and picture moving. For alpha.6, a developer build of the desktop app was run there and opened all 52 of our donated Publisher files in the window; the alpha.6 download itself has not yet been run by hand on a PC. Typing into table cells by hand and printing were not tried on that calendar. With an earlier alpha, the app launched, opened a Publisher test file, a flyer and a business card were built in it, saved, reopened after a restart, exported to PDF, and printed on one inkjet printer. Windows system fonts were found. Other PCs and printers are untested, so you may find problems we have not.
- **Our real-file testing is small.** We have tested with public sample files from the Apache POI project and with files we generated for testing. We do not have a collection of real people's Publisher files. That is why we are asking for yours.
- **Real files often open with warnings.** Of 24 real Apache test files (re-run on the alpha.6 code): 21 opened, every one with notes or warnings, including the 2 Publisher 98 and 2000 files that earlier releases refused, and 3 were deliberately damaged test files that were correctly rejected. Opening is not a claim that a file matches Publisher; we have not compared them with Publisher. A warning means something was not converted fully. No warning does not prove the copy is perfect, because not every loss produces a warning. Always check the result against your original.

## From a .pub file to a finished page

We opened Apache's public `Sample2.pub` test file in NiftyDesign, then built a flyer and a business card, saved the document, and exported PDF. These are Windows screenshots.

<table>
  <tr>
    <td align="center"><img src="docs/screenshots/windows-sample2-opened.png" alt="Sample2.pub opened in NiftyDesign on Windows"><br><sub>1. Sample2.pub, opened</sub></td>
    <td align="center"><img src="docs/screenshots/windows-flyer-page.png" alt="The flyer page"><br><sub>2. The flyer page</sub></td>
    <td align="center"><img src="docs/screenshots/windows-card-page.png" alt="The business card page"><br><sub>3. The business card page</sub></td>
  </tr>
</table>

## Will my file open?

These are results from our own checks. Only nine test files have been compared side by side with Publisher reference images.

| What | Status | Detail |
|---|---|---|
| Publisher 2002 and newer files | Opens, with warnings | Most real files open with warnings. Check against your original. |
| Publisher 97, 98, 2000 files | Experimental recovery | Opens a new document with the text at its stored positions where they can be read, with fonts and sizes, bitmap pictures, the stored drawings of WordArt and clip art, and some frame fills. Some older files open as text only on an A4 page. Shapes, lines, tables, most colours (built-in colour schemes store none), symbol-font characters and exact page order are not recovered. One early flat file format is still refused. |
| Text, colours, bullets | Works | Tested on our sample files. |
| Fonts | Partly | Installed fonts are used (Arial and Times New Roman were found on the test PC). Microsoft fonts that are not installed are replaced by a similar available font, so spacing and line breaks can change. |
| Shapes, lines, fills, shadows | Partly | Common shapes, lines, fills and shadows work. Curves and polylines are editable paths and the heart draws as a heart. Other shape types can still come in as rectangles, with a warning. |
| Pictures | Mostly works | PNG, JPEG, BMP. PICT and some clip art may look wrong. |
| Tables | Partly | Cell text is drawn (checked on the eight Apache test tables and on a calendar with one table per month). Files with several tables get each table's text in its cells only when every check passes; otherwise the old behaviour is kept and a warning says why. A table frame shorter than its stored rows is made taller so the last rows are not cut off. Cell fills, borders, padding and merged-cell text are still not decoded, and row positions can differ by about 0.01 inch for a reason we have not found. Check tables against your original. |
| Calendar year (Table > Calendar > Set Year) | Works on the issue 44 calendar | Retypes headings, day numbers and week rows for any year 1900 to 2200 in one undo step. English full month names and a Sun-Sat or Mon-Sun weekday row only. See [docs/calendar-year.md](docs/calendar-year.md). |
| WordArt | Partly | Default upward arch uses editable paths fitted from measured font advances. Circle and other warps stay straight. |
| Numbered lists, custom tab stops | Not yet | Lost on import. |
| Save as `.designcraft` and reopen | Works | Tested after a full restart. |
| Export to PDF | Works | Tested on Windows. |
| Printing | Worked on one printer | Tested on one inkjet printer. Other printers are untested. |

Microsoft fonts may be substituted with available fonts when they are not installed. Original font names are kept, but spacing and line breaks can change.

The full list is in [Known limitations](docs/KNOWN-LIMITATIONS.md).

## Screenshots from the alpha.4 build

These are screenshots of the NiftyDesign window itself, opening Publisher test files with the alpha.4 build. They are kept as they were and have not been retaken. Screenshots of the alpha.5 calendar and Set Year are in [issue 44](https://github.com/srt8hellcat2-ui/niftydesign/issues/44).

<table>
<tr>
<td><img src="docs/demo/alpha4/app-heart.png" width="420" alt="NiftyDesign window showing a heart shape opened from a Publisher file"><br><sub>A heart shape from a Publisher file (shown in the alpha.4 build)</sub></td>
<td><img src="docs/demo/alpha4/app-curve.png" width="420" alt="NiftyDesign window showing a curve opened from a Publisher file"><br><sub>A curve, now an editable path (shown in the alpha.4 build)</sub></td>
</tr>
<tr>
<td><img src="docs/demo/alpha4/app-polyline.png" width="420" alt="NiftyDesign window showing a polyline opened from a Publisher file"><br><sub>A polyline, now an editable path (shown in the alpha.4 build)</sub></td>
<td><img src="docs/demo/alpha4/app-arch-wordart.png" width="420" alt="NiftyDesign window showing arched WordArt opened from a Publisher file"><br><sub>Arched WordArt as editable curved text (shown in the alpha.4 build)</sub></td>
</tr>
<tr>
<td><img src="docs/demo/alpha4/app-sample2.png" width="420" alt="NiftyDesign window showing Apache's public Sample2.pub test file"><br><sub>A real Publisher file (Apache's public Sample2.pub test file)</sub></td>
<td><img src="docs/demo/alpha4/app-flyer.png" width="420" alt="NiftyDesign window showing a flyer built in the app"><br><sub>A flyer built in NiftyDesign with text and shapes only</sub></td>
</tr>
</table>

The flyer is also available as a [PDF](docs/demo/alpha4/alpha4-flyer.pdf), a [PNG](docs/demo/alpha4/alpha4-flyer.png) and an [editable `.designcraft` file](docs/demo/alpha4/alpha4-flyer.designcraft). The saved copy of the Sample2 file is [here](docs/demo/alpha4/alpha4-sample2-copy.designcraft); the original `.pub` is never changed. The earlier coffee-shop flyer and business card are still in `docs/demo/coffee-shop`.

## Where NiftyDesign stands (alpha.11)

**Done**

- ✅ Opens Publisher 2002+ files as an editable copy; originals untouched
- ✅ Text, colours and bullets
- ✅ Pictures (PNG, JPEG, BMP)
- ✅ Lines, fills, shadows and common shapes
- ✅ Curves and polylines as editable paths (since alpha.4)
- ✅ The heart shape (since alpha.4)
- ✅ Upward-arch WordArt as editable curved text (since alpha.4)
- ✅ Missing fonts replaced by the closest available font (since alpha.4)
- ✅ No font pop-up window when you open a file (since alpha.4)
- ✅ Calendar-style files with one table per month open complete: cell text of multi-table files is placed in its cells, and a table frame shorter than its stored rows is made taller so the last rows are not cut off (checked on the issue 44 calendar)
- ✅ Table > Calendar > Set Year retypes headings, day numbers and week rows for any year 1900 to 2200 in one undo step ([docs/calendar-year.md](docs/calendar-year.md))
- ✅ Pictures can be selected, moved, resized and replaced (File > Place)
- ✅ Based on DesignCraft 0.22.0
- ✅ Publisher 97, 98 and 2000 files open with experimental partial recovery (new in alpha.6; see the table above for what is and is not recovered)
- ✅ Table text
- ✅ Save as `.designcraft` and reopen
- ✅ Export to PDF, and printing (tested on one printer)
- ✅ [Command-line folder conversion to PDF](docs/folder-convert.md), with one report of results and things to check

**Partly**

- 🟡 Fonts: missing Microsoft fonts are substituted; line breaks can change
- 🟡 Tables: fills, borders, padding and merged cells are not decoded; cell text for multi-table files is placed only when every check passes, otherwise the old behaviour plus a warning
- 🟡 Set Year: English full month names and a Sun-Sat or Mon-Sun weekday row only; a calendar edited here saves as `.designcraft`, not `.pub`
- 🟡 Other shape types can still come in as rectangles, with a warning
- 🟡 WordArt: circle and other warps stay straight text
- 🟡 Real files: most open with warnings; check them against the original
- 🟡 Page numbers: written as "Page #" or a footer holding only "#" they become a live page number (since alpha.11); dates and other fields are still left out with a warning

**Not yet**

- ⬜ Saving back to `.pub`
- ⬜ Typing into table cells by hand and printing were not tried on the issue 44 calendar
- ⬜ Numbered lists and custom tab stops
- ⬜ A signed download (Windows shows a warning for now)
- ⬜ Testing on a second Windows PC, and on more printers

**Still needs research** (we do not yet know how Publisher stores or does these)

- 🔬 How Publisher fits text to a frame (some headlines get cut off)
- 🔬 Table cell fills, borders, padding and the small row-position drift
- 🔬 How Publisher bends letters in circle, wave and other WordArt
- 🔬 Numbered lists and custom tab stops (we need sample files)
- 🔬 Publisher 97, 98 and 2000 files (alpha.11 recovers text, fonts, pictures and WordArt previews; shapes, most fills and colours, lines, tables and symbol fonts are still research, see the [roadmap](ROADMAP.md) and the [parity plan](docs/pub-format/parity-roadmap.md))

Real-file check: of 24 real Apache test files (checked on the alpha.6 code), 21 opened (all with notes or warnings, including the 2 Publisher 98 and 2000 files) and 3 were deliberately damaged test files that were correctly rejected. On the alpha.10 code, 51 of 52 older donated files opened (the one that does not is not a Publisher file) and all 28 further donated files opened (two Publisher 98 files, one text-only older file and 25 from Publisher 2002 and newer); all 142 controlled files imported when last checked. We have compared only a small number of files with Publisher's own images or PDFs, so none of this is a claim that files match Publisher. Follow along in [the tracking issue](https://github.com/srt8hellcat2-ui/niftydesign/issues/2).

## Publisher 97, 98 and 2000 files: what works and what does not

These older files use a different format from Publisher 2002 and newer, so NiftyDesign reads them with a separate, experimental reader. It builds a **new, editable document** from what it can read. It is not the original layout, and it is not a replacement for opening the file in Publisher. Checked on 52 real files donated for testing: 51 open (32 through this reader, 19 through the normal importer), and 1 does not open because it is not a Publisher file.

**Works**

- ✅ Text, in editable text frames, at the stored position and size of each frame
- ✅ Fonts, sizes, bold, italic, underline and alignment (a font that is not installed is replaced by a similar one)
- ✅ Text colours that Publisher stored as an exact colour
- ✅ Bitmap pictures (photos and scans), at their stored positions
- ✅ WordArt and clip art, as non-editable pictures of the stored drawing (including vector clip art stored directly in the file)
- ✅ Page numbers written as "Page #", as a live page-number field
- ✅ Characters of the Symbol font (bullets, Greek letters, arrows, maths signs) as real characters
- ✅ Outline boxes around frames, with their stored line weight
- ✅ Black filled frames with white text, and black frame borders
- ✅ Pages in the order stored in the file, with Publisher's blank master pages left out
- ✅ Page size, read from the file: in all 28 sample files that store one it is an exact standard paper size (Letter, Legal, half-letter or a 5 x 8 in card); three Publisher 97 files store none and get A4; a note says it was not compared with Publisher's own page setup
- ✅ Frames made tall enough to hold their text, without running into the object below or off the page
- ✅ Panels, bands and backgrounds with no text, as empty frames with their border and their fill when the fill is black, an exact colour or a colour-scheme colour we can read (a purple page background, a lavender text panel)
- ✅ A note on screen says it is a recovery, and the original file is never changed

**Partly**

- 🟡 Text size: the replacement fonts are often wider, so type can be shrunk a little, and a very long story in one frame can still show as overset. **We need:** a Publisher 97, 98 or 2000 file whose text looks cut off or too small here, together with the PDF Publisher made from it (File, Print, choose a PDF printer) and the names of the fonts it uses
- 🟡 Colours: exact colours, black, panel fills from the document's colour scheme (entries 1 to 5, where the swatch is known), the fill numbers of the standard colour grid, gradient panels (drawn in their first colour) and text coloured by scheme entries 1 to 5 are read; text on a dark fill is made light. Not read: colours that the scheme lists by number, shaded (tinted) fills, scheme entries 6 and 7, the 17 greys. **We need:** a Publisher 97, 98 or 2000 file with the PDF Publisher made from it, best a one-page file with a few boxes each filled with a different scheme colour and a lighter shade of it, saved from a built-in colour scheme
- 🟡 The eight earliest files (an older file format) open as text only, on one A4 page, with no layout, fonts or pictures. **We need:** more files in that format (Publisher 95 or 97 era) with the PDF made from them, even one-page ones

**Not yet**

- ⬜ Shapes, lines and arrows (arrows can appear as plain boxes). **We need:** a Publisher 97, 98 or 2000 file with one rectangle, one ellipse, one straight line, one arrow and one filled box with a thick outline, and the PDF made from it
- ⬜ Shape fill and line colours. **We need:** the same file, with each shape in a different standard colour (red, blue, green, yellow) and a different line colour and weight, and its PDF
- ⬜ Tables, and cropped pictures. **We need:** a Publisher 97, 98 or 2000 file with a 3 by 3 table with one word in each cell (and one with a merged cell), and a file with a picture cropped in Publisher, each with its PDF
- ⬜ Characters of other symbol fonts such as Wingdings (they can show as boxes). **We need:** a Publisher 97, 98 or 2000 file with a text box using Wingdings and Webdings characters, and its PDF
- ⬜ Date fields and page numbers in any other form. **We need:** a Publisher 97, 98 or 2000 file with an inserted date field and page-number field, and its PDF
- ⬜ Saving back to `.pub`

Files from before 2002 are hard to find, which is why every item above says what we need. If you have any, even a one-page file, see [docs/SAMPLE-REQUEST.md](docs/SAMPLE-REQUEST.md). The PDF matters as much as the file: it shows what Publisher itself drew, so we can check our result against it.

Keep your original file, and compare the result with it before you rely on it. The details, with the evidence for each, are in [docs/pub-format/legacy-minimal-reader.md](docs/pub-format/legacy-minimal-reader.md).

## Install

1. Download the zip from the [latest release](https://github.com/srt8hellcat2-ui/niftydesign/releases) (currently `v0.22.0-nifty-alpha.11`).
2. Right-click the zip and choose **Extract All**.
3. Open the new folder and double-click `designcraft.exe`.
4. Windows may warn you because the alpha is not signed. Choose **More info**, then **Run anyway**. If Windows instead says "An Application Control policy has blocked this file", Smart App Control has blocked it and offers no Run anyway option. Trying again later sometimes helps. See [Known limitations](docs/KNOWN-LIMITATIONS.md#windows-smart-app-control-can-block-this-app).

<details>
<summary>Want to verify the download? (optional)</summary>

Each release file shows a SHA-256 value on the Releases page. In PowerShell, run `Get-FileHash .\NiftyDesign-...-windows-x64.zip` and compare it with the `.sha256` file.
</details>

Full steps: [docs/TESTER-INSTALL.md](docs/TESTER-INSTALL.md). If the app misbehaves it writes a log. Attach `%APPDATA%\DesignCraft\logs\designcraft.log` to your report if you can.

## Bring your file, tell us what broke

You are among the first to run this. Whatever you find, good or bad, helps.

1. Open an [issue](https://github.com/srt8hellcat2-ui/niftydesign/issues/new/choose) with the bug form or the "file failed to open" form.
2. Tell us your NiftyDesign version, your Windows version, what you did, what happened, and the warning text if there was any.
3. Issues are public. Attach a `.pub` only if everyone may see it, and never post private information. Not sure? Leave the file out and describe the problem.
4. Looking for files? Here is what helps most: [docs/SAMPLE-REQUEST.md](docs/SAMPLE-REQUEST.md). Files from Publisher 2002 to 2010, and files with tables, numbered lists, WordArt or tab stops, are especially useful.

How we handle reports: [docs/TRIAGE.md](docs/TRIAGE.md). Security problems: [SECURITY.md](SECURITY.md).

## Common questions

**How do I open a .pub file without Microsoft Publisher?**
Download NiftyDesign for Windows from the [latest release](https://github.com/srt8hellcat2-ui/niftydesign/releases), start it, choose **Open** and pick your .pub file. It works with files from Publisher 2002 and newer. It opens a converted copy as a new, unsaved document and never changes your original file.

**Can I convert a .pub file to PDF for free?**
Yes. Open the file, then export PDF. Check the PDF against your original: some features, such as table fills and borders and numbered lists, are not converted yet. WordArt letter fitting remains approximate. See [Known limitations](docs/KNOWN-LIMITATIONS.md).

**Is there a free alternative to Microsoft Publisher?**
NiftyDesign is an early, unofficial alpha built to open and edit existing .pub files. It is not a full Publisher replacement. Other free tools that can import Publisher files include LibreOffice Draw and Scribus.

**Does it open old Publisher 97, 98 or 2000 files?**
Only partly. From alpha.6 they open through an experimental recovery instead of being refused: a new document with the text where it was stored (where that can be read), with its fonts and sizes, plus the bitmap pictures, the stored pictures of WordArt and clip art, and some frame fills. Some older files open as text only on one A4 page. Shapes, lines, tables and most colours are not recovered, symbol-font characters can show as boxes, and pages may come out in the wrong order. One early flat file format is still refused. Alpha.5 and earlier refuse these files. Keep your original file, and compare the result with it.

**Microsoft is retiring Publisher. What happens to my files?**
Microsoft set October 1, 2026 as the date Publisher is retired and loses support. Your .pub files stay on your computer, but the program that edits them is going away. NiftyDesign is one way to keep opening them. Keep your original files either way.

**Why does Windows warn me or block it?**
The alpha is not code-signed yet, so Windows SmartScreen or Smart App Control may warn about it or block it the first time. The [install steps](#install) explain what to do, and [Known limitations](docs/KNOWN-LIMITATIONS.md) says what we saw on our own test PC.

## Credits and license

Based on **DesignCraft** by the ArtCraft team, licensed MIT OR Apache-2.0. The Publisher importer and NiftyDesign changes are by srt8hellcat2-ui, written clean-room ([how](docs/CLEANROOM.md)). Thanks to everyone who shares sample files, listed with their permission.

See [NOTICE](NOTICE), [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
